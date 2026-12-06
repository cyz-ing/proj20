use super::{
    block_cache_sync_all, get_block_cache, BlockDevice, DirEntry, DiskInode, DiskInodeType,
    EasyFileSystem, DIRENT_SZ,
};
use alloc::string::String;
use alloc::sync::Arc;
use alloc::vec::Vec;
use spin::Mutex;
/// Virtual filesystem layer over easy-fs
pub struct Inode {
    id: u32,
    block_id: usize,
    block_offset: usize,
    fs: Arc<Mutex<EasyFileSystem>>,
    block_device: Arc<dyn BlockDevice>,
}

impl Inode {
    /// Maximum file name length in bytes.
    pub const NAME_MAX: usize = DirEntry::NAME_MAX;

    /// Create a vfs inode
    pub(crate) fn new(
        id: u32,
        block_id: u32,
        block_offset: usize,
        fs: Arc<Mutex<EasyFileSystem>>,
        block_device: Arc<dyn BlockDevice>,
    ) -> Self {
        Self {
            id,
            block_id: block_id as usize,
            block_offset,
            fs,
            block_device,
        }
    }

    /// Call a function over a disk inode to read it
    fn read_disk_inode<V>(&self, f: impl FnOnce(&DiskInode) -> V) -> V {
        get_block_cache(self.block_id, Arc::clone(&self.block_device))
            .lock()
            .read(self.block_offset, f)
    }

    /// Call a function over a disk inode to modify it
    fn modify_disk_inode<V>(&self, f: impl FnOnce(&mut DiskInode) -> V) -> V {
        get_block_cache(self.block_id, Arc::clone(&self.block_device))
            .lock()
            .modify(self.block_offset, f)
    }

    fn entries<'a>(&'a self, disk_inode: &'a DiskInode) -> impl Iterator<Item = DirEntry> + 'a {
        assert!(disk_inode.is_dir());
        (0..disk_inode.size as usize / DIRENT_SZ).map(|index| {
            let mut dirent = DirEntry::empty();
            assert_eq!(
                disk_inode.read_at(DIRENT_SZ * index, dirent.as_bytes_mut(), &self.block_device),
                DIRENT_SZ,
            );
            dirent
        })
    }

    fn valid_name(name: &str) -> bool {
        !name.is_empty() && name.len() <= DirEntry::NAME_MAX && !name.as_bytes().contains(&0)
    }

    fn open_inode(&self, id: u32, fs: &mut EasyFileSystem) -> Arc<Inode> {
        if let Some(inode) = fs.open_inodes.get(&id).and_then(|inode| inode.upgrade()) {
            return inode;
        }
        let (block_id, offset) = fs.get_disk_inode_pos(id);
        let inode = Arc::new(Self::new(
            id,
            block_id,
            offset,
            self.fs.clone(),
            self.block_device.clone(),
        ));
        fs.open_inodes.insert(id, Arc::downgrade(&inode));
        inode
    }

    /// Find inode under current inode by name
    pub fn find(&self, name: &str) -> Option<Arc<Inode>> {
        if !Self::valid_name(name) {
            return None;
        }
        let mut fs = self.fs.lock();
        let id = self.read_disk_inode(|dir| {
            self.entries(dir)
                .find(|entry| entry.name() == name)
                .map(|entry| entry.inode_number())
        })?;
        Some(self.open_inode(id, &mut fs))
    }

    /// Increase the size of a disk inode
    fn increase_size(
        &self,
        new_size: u32,
        disk_inode: &mut DiskInode,
        fs: &mut EasyFileSystem,
    ) -> Option<()> {
        if new_size < disk_inode.size {
            return Some(());
        }
        // 先按“新增块数”批量申请数据块，再一次性扩容 inode。
        let blocks_needed = disk_inode.blocks_num_needed(new_size);
        let mut v: Vec<u32> = Vec::new();
        for _ in 0..blocks_needed {
            let Some(block) = fs.try_alloc_data() else {
                for block in v {
                    fs.dealloc_data(block);
                }
                return None;
            };
            v.push(block);
        }
        disk_inode.increase_size(new_size, v, &self.block_device);
        Some(())
    }

    fn insert_entry(
        &self,
        dir: &mut DiskInode,
        name: &str,
        id: u32,
        fs: &mut EasyFileSystem,
    ) -> Option<()> {
        let vacant = self.entries(dir).position(|entry| entry.name().is_empty());
        let offset = vacant.map_or(dir.size as usize, |index| index * DIRENT_SZ);
        self.increase_size((offset + DIRENT_SZ) as u32, dir, fs)?;
        let dirent = DirEntry::new(name, id);
        assert_eq!(
            dir.write_at(offset, dirent.as_bytes(), &self.block_device),
            DIRENT_SZ,
        );
        Some(())
    }

    /// Create an inode and a directory entry for a previously unused name.
    pub fn create(&self, name: &str) -> Option<Arc<Inode>> {
        if !Self::valid_name(name) {
            return None;
        }
        let mut fs = self.fs.lock();
        if self.read_disk_inode(|dir| self.entries(dir).any(|entry| entry.name() == name)) {
            return None;
        }
        let new_inode_id = fs.try_alloc_inode()?;
        if self
            .modify_disk_inode(|dir| self.insert_entry(dir, name, new_inode_id, &mut fs))
            .is_none()
        {
            fs.dealloc_inode(new_inode_id);
            return None;
        }
        let (new_inode_block_id, new_inode_block_offset) = fs.get_disk_inode_pos(new_inode_id);
        get_block_cache(new_inode_block_id as usize, Arc::clone(&self.block_device))
            .lock()
            .modify(new_inode_block_offset, |new_inode: &mut DiskInode| {
                new_inode.initialize(DiskInodeType::File);
            });
        block_cache_sync_all();
        Some(self.open_inode(new_inode_id, &mut fs))
    }

    /// Insert a second name for an existing file in the flat directory.
    pub fn link(&self, src: &str, dst: &str) -> Option<()> {
        if !Self::valid_name(src) || !Self::valid_name(dst) || src == dst {
            return None;
        }
        let mut fs = self.fs.lock();
        self.modify_disk_inode(|dir| {
            let mut id = None;
            for entry in self.entries(dir) {
                if entry.name() == dst {
                    return None;
                }
                if entry.name() == src {
                    id = Some(entry.inode_number());
                }
            }
            self.insert_entry(dir, dst, id?, &mut fs)
        })?;
        block_cache_sync_all();
        Some(())
    }

    /// Remove one name and reclaim the inode after the last open handle closes.
    pub fn unlink(&self, name: &str) -> Option<()> {
        if !Self::valid_name(name) {
            return None;
        }
        let mut fs = self.fs.lock();
        let (id, remaining) = self.modify_disk_inode(|dir| {
            let (index, entry) = self
                .entries(dir)
                .enumerate()
                .find(|(_, entry)| entry.name() == name)?;
            let id = entry.inode_number();
            assert_eq!(
                dir.write_at(index * DIRENT_SZ, DirEntry::empty().as_bytes(), &self.block_device),
                DIRENT_SZ,
            );
            let remaining = self
                .entries(dir)
                .any(|entry| entry.inode_number() == id && !entry.name().is_empty());
            Some((id, remaining))
        })?;
        if !remaining {
            if fs.open_inodes.contains_key(&id) {
                fs.orphaned_inodes.insert(id);
            } else {
                Self::reclaim_inode(id, &mut fs);
            }
        }
        block_cache_sync_all();
        Some(())
    }

    /// Return the inode number, directory flag and current hard-link count.
    pub fn metadata(&self) -> (u32, bool, u32) {
        let fs = self.fs.lock();
        let is_dir = self.read_disk_inode(DiskInode::is_dir);
        let count = if self.id == 0 {
            1
        } else {
            let (block, offset) = fs.get_disk_inode_pos(0);
            get_block_cache(block as usize, self.block_device.clone())
                .lock()
                .read(offset, |dir| {
                    self.entries(dir)
                        .filter(|entry| entry.inode_number() == self.id && !entry.name().is_empty())
                        .count()
                }) as u32
        };
        (self.id, is_dir, count)
    }

    /// List inodes by id under current inode
    pub fn readdir(&self) -> Vec<String> {
        let _fs = self.fs.lock();
        self.read_disk_inode(|disk_inode| {
            self.entries(disk_inode)
                .filter(|entry| !entry.name().is_empty())
                .map(|entry| String::from(entry.name()))
                .collect()
        })
    }

    /// Read data from current inode
    pub fn read_at(&self, offset: usize, buf: &mut [u8]) -> usize {
        let _fs = self.fs.lock();
        self.read_disk_inode(|disk_inode| disk_inode.read_at(offset, buf, &self.block_device))
    }

    /// Write data to current inode
    pub fn write_at(&self, offset: usize, buf: &[u8]) -> usize {
        let mut fs = self.fs.lock();
        let size = self.modify_disk_inode(|disk_inode| {
            if self
                .increase_size((offset + buf.len()) as u32, disk_inode, &mut fs)
                .is_none()
            {
                return 0;
            }
            disk_inode.write_at(offset, buf, &self.block_device)
        });
        block_cache_sync_all();
        size
    }

    /// Clear the data in current inode
    pub fn clear(&self) {
        let mut fs = self.fs.lock();
        self.modify_disk_inode(|disk_inode| Self::clear_blocks(disk_inode, &mut fs));
        block_cache_sync_all();
    }

    fn clear_blocks(disk_inode: &mut DiskInode, fs: &mut EasyFileSystem) {
        for block in disk_inode.clear_size(&fs.block_device) {
            fs.dealloc_data(block);
        }
    }

    fn reclaim_inode(id: u32, fs: &mut EasyFileSystem) {
        let (block, offset) = fs.get_disk_inode_pos(id);
        get_block_cache(block as usize, fs.block_device.clone())
            .lock()
            .modify(offset, |disk_inode| Self::clear_blocks(disk_inode, fs));
        fs.dealloc_inode(id);
    }
}

impl Drop for Inode {
    fn drop(&mut self) {
        if self.id == 0 {
            return;
        }
        let mut fs = self.fs.lock();
        // A lookup can replace an expired Weak while its previous Inode is dropping.
        if fs
            .open_inodes
            .get(&self.id)
            .is_some_and(|inode| core::ptr::eq(inode.as_ptr(), self))
        {
            fs.open_inodes.remove(&self.id);
            if fs.orphaned_inodes.remove(&self.id) {
                Self::reclaim_inode(self.id, &mut fs);
                block_cache_sync_all();
            }
        }
    }
}
