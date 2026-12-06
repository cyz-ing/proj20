use std::sync::{Arc, Mutex};
use tg_rcore_tutorial_easy_fs::{BLOCK_SZ, BlockDevice, EasyFileSystem};

struct RamDisk(Mutex<Vec<[u8; BLOCK_SZ]>>);

impl BlockDevice for RamDisk {
    fn read_block(&self, block: usize, buffer: &mut [u8]) {
        buffer.copy_from_slice(&self.0.lock().unwrap()[block]);
    }

    fn write_block(&self, block: usize, buffer: &[u8]) {
        self.0.lock().unwrap()[block].copy_from_slice(buffer);
    }
}

#[test]
fn aliases_keep_unlinked_data_alive_and_reclaim_inode_and_blocks_on_close() {
    const DISK_BLOCKS: u32 = 1200;
    const FILE_BLOCKS: usize = 32;
    let device = Arc::new(RamDisk(Mutex::new(vec![[0; BLOCK_SZ]; DISK_BLOCKS as usize])));
    let fs = EasyFileSystem::create(device.clone(), DISK_BLOCKS, 1);
    let root = EasyFileSystem::root_inode(&fs);
    let file = root.create("original").unwrap();
    let id = file.metadata().0;

    let expected_blocks: Vec<_> = {
        let mut fs = fs.lock();
        // 32 data blocks and one indirect block.
        let blocks: Vec<_> = (0..=FILE_BLOCKS).map(|_| fs.alloc_data()).collect();
        for &block in &blocks {
            fs.dealloc_data(block);
        }
        blocks
    };
    let contents = vec![93u8; FILE_BLOCKS * BLOCK_SZ];
    assert_eq!(file.write_at(0, &contents), contents.len());
    assert!(root.link("original", "alias").is_some());
    assert!(root.link("original", "original").is_none());
    assert!(root.link("original", "alias").is_none());
    let alias = root.find("alias").unwrap();
    assert!(Arc::ptr_eq(&file, &alias));
    assert_eq!(alias.metadata(), (id, false, 2));

    assert!(root.unlink("original").is_some());
    assert_eq!(alias.metadata().2, 1);
    assert!(root.unlink("alias").is_some());
    assert_eq!(alias.metadata().2, 0);
    assert!(root.unlink("alias").is_none());
    assert!(root.readdir().is_empty());
    let replacement = root.create("replacement").unwrap();
    assert_ne!(replacement.metadata().0, id);
    let mut data = vec![0; contents.len()];
    assert_eq!(alias.read_at(0, &mut data), data.len());
    assert_eq!(data, contents);
    drop(file);
    assert_eq!(alias.metadata().0, id);
    drop(alias);

    let reused = root.create("reused").unwrap();
    assert_eq!(reused.metadata(), (id, false, 1));
    assert_eq!(reused.read_at(0, &mut data), 0);
    {
        let mut fs = fs.lock();
        let recycled: Vec<_> = (0..=FILE_BLOCKS).map(|_| fs.alloc_data()).collect();
        assert_eq!(recycled, expected_blocks);
        for block in recycled {
            fs.dealloc_data(block);
        }
    }
    assert!(root.link("reused", "persistent").is_some());
    drop(reused);
    drop(replacement);
    drop(root);
    drop(fs);
    let opened = EasyFileSystem::open(device);
    let reopened = EasyFileSystem::root_inode(&opened);
    assert_eq!(reopened.find("persistent").unwrap().metadata(), (id, false, 2));
}
