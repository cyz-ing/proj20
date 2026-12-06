//! 进程管理模块
//!
//! 与第五章相比，本章的 `Process` 新增了**文件描述符表**（`fd_table`）字段，
//! 每个进程拥有自己的 fd_table，统一管理标准 I/O 和磁盘文件。
//!
//! ## 文件描述符表
//!
//! | fd | 用途 |
//! |----|------|
//! | 0 | 标准输入（stdin） |
//! | 1 | 标准输出（stdout） |
//! | 2 | 标准错误（stderr） |
//! | 3+ | 普通文件（通过 open 系统调用分配） |
//!
//! 教程阅读建议：
//!
//! - 先看 `from_elf`：理解用户地址空间与初始 fd_table 如何构建；
//! - 再看 `fork`：观察地址空间和文件描述符的继承规则；
//! - 最后看 `change_program_brk`：理解用户堆扩缩时的页映射变化。

use crate::{build_flags, map_portal, parse_flags, Sv39, Sv39Manager};
use alloc::vec::Vec;
use core::ops::Range;
use spin::Mutex;
use tg_easy_fs::FileHandle;
use tg_kernel_context::{foreign::ForeignContext, LocalContext};
use tg_kernel_vm::{
    page_table::{MmuMeta, VAddr, VmFlags, VmMeta, VPN},
    AddressSpace,
};
use tg_task_manage::ProcId;
use xmas_elf::{
    header::{self, HeaderPt2, Machine},
    program, ElfFile,
};

type UserSpace = AddressSpace<Sv39, Sv39Manager>;
const PAGE_SIZE: usize = 1 << Sv39::PAGE_BITS;

/// 进程结构体
///
/// 每个进程拥有独立的地址空间和执行上下文。
/// 进程是操作系统管理的基本单位，包含运行程序所需的所有资源。
pub struct Process {
    /// 进程标识符（PID），创建后不可变
    pub pid: ProcId,
    /// 用户态上下文，包含 satp 和通用寄存器
    /// ForeignContext 支持跨地址空间的 Trap 切换（通过异界传送门）
    pub context: ForeignContext,
    /// 进程的独立地址空间，用户页逐页独立分配。
    pub address_space: UserSpace,
    /// 文件描述符表，前三项对应标准输入、输出和错误。
    pub fd_table: Vec<Option<Mutex<FileHandle>>>,
    /// 堆底地址（ELF 加载的最高地址的下一页）
    pub heap_bottom: usize,
    /// 当前程序 break 位置（堆顶），通过 sbrk 调整
    pub program_brk: usize,
    /// 已累计的调度步数。
    pub stride: u128,
    /// 用于计算调度步长的进程优先级。
    pub priority: usize,
}

impl Process {
    const DEFAULT_PRIORITY: usize = 16;
    /// exec 系统调用的核心实现：用新程序替换当前进程
    ///
    /// 替换地址空间和上下文，并保留 PID 和文件描述符表。
    /// 原有的地址空间会被释放，物理页面被回收。
    pub fn exec(&mut self, elf: ElfFile) -> Option<()> {
        let proc = Process::from_elf(elf)?;
        let old_space = core::mem::replace(&mut self.address_space, proc.address_space);
        Self::release_space(old_space);
        self.context = proc.context;
        self.heap_bottom = proc.heap_bottom;
        self.program_brk = proc.program_brk;
        Some(())
    }

    /// fork 系统调用的核心实现：复制当前进程创建子进程
    ///
    /// 深拷贝父进程的地址空间（包括所有映射的物理页面），
    /// 子进程获得独立的 PID 和地址空间，但初始上下文与父进程相同。
    pub fn fork(&mut self) -> Option<Process> {
        // 分配新的 PID
        let pid = ProcId::new();
        // 复制父进程的完整地址空间（深拷贝所有页表和物理页面数据）
        let mut address_space = UserSpace::try_new()?;
        if self.copy_user_pages(&mut address_space).is_none() {
            Self::release_space(address_space);
            return None;
        }
        // 在子进程地址空间中映射异界传送门
        map_portal(&address_space);
        // 复制父进程的用户态上下文（通用寄存器状态）
        let context = self.context.context.clone();
        // 构建子进程的 satp 值（Mode=Sv39 | 根页表物理页号）
        let satp = (8 << 60) | address_space.root_ppn().val();
        let foreign_ctx = ForeignContext { context, satp };
        // 复制父进程的文件描述符表
        // 子进程继承父进程所有已打开的文件
        let mut new_fd_table: Vec<Option<Mutex<FileHandle>>> = Vec::new();
        for fd in self.fd_table.iter_mut() {
            if let Some(file) = fd {
                new_fd_table.push(Some(Mutex::new(file.get_mut().clone())));
            } else {
                new_fd_table.push(None);
            }
        }
        Some(Self {
            pid,
            context: foreign_ctx,
            fd_table: new_fd_table,
            address_space,
            heap_bottom: self.heap_bottom,
            program_brk: self.program_brk,
            stride: 0,
            priority: Self::DEFAULT_PRIORITY,
        })
    }

    fn copy_user_pages(&self, child: &mut UserSpace) -> Option<()> {
        for range in &self.address_space.areas {
            let vpn = range.start;
            let flags = self.address_space.page_flags(vpn)?;
            if !child.try_map_page(vpn, flags) {
                return None;
            }
            let source = self.address_space.translate::<u8>(vpn.base(), VmFlags::VALID)?;
            let target = child.translate::<u8>(vpn.base(), VmFlags::VALID)?;
            // SAFETY: 两个独立地址空间各自拥有一个完整、已经分配的物理页。
            unsafe { core::ptr::copy_nonoverlapping(source.as_ptr(), target.as_ptr(), PAGE_SIZE) };
        }
        Some(())
    }

    /// 从 ELF 文件创建新进程
    ///
    /// 解析流程：
    /// 1. 验证 ELF 头（必须是 RISC-V 64 位可执行文件）
    /// 2. 遍历 LOAD 类型的程序段，映射到新地址空间
    /// 3. 记录最高虚拟地址作为堆底
    /// 4. 分配并映射用户栈（2 页 = 8 KiB）
    /// 5. 映射异界传送门页面
    /// 6. 创建用户态上下文，设置入口地址和栈指针
    pub fn from_elf(elf: ElfFile) -> Option<Self> {
        // 验证 ELF 头：必须是 RISC-V 64 位可执行文件
        let entry = match elf.header.pt2 {
            HeaderPt2::Header64(pt2)
                if pt2.type_.as_type() == header::Type::Executable
                    && pt2.machine.as_machine() == Machine::RISC_V =>
            {
                pt2.entry_point as usize
            }
            _ => None?,
        };

        let mut address_space = UserSpace::try_new()?;
        let stack_top = 1 << 38;
        let Some(heap_bottom) = Self::load_user_image(&mut address_space, elf, stack_top) else {
            Self::release_space(address_space);
            return None;
        };
        map_portal(&address_space);

        let mut context = LocalContext::user(entry);
        let satp = (8 << 60) | address_space.root_ppn().val();
        *context.sp_mut() = stack_top;
        Some(Self {
            pid: ProcId::new(),
            context: ForeignContext { context, satp },
            address_space,
            // 初始化文件描述符表：预留 stdin(0)、stdout(1)、stderr(2)
            fd_table: vec![
                Some(Mutex::new(FileHandle::empty(true, false))),  // fd 0: stdin（可读）
                Some(Mutex::new(FileHandle::empty(false, true))),  // fd 1: stdout（可写）
                Some(Mutex::new(FileHandle::empty(false, true))),  // fd 2: stderr（可写）
            ],
            heap_bottom,
            program_brk: heap_bottom,
            stride: 0,
            priority: Self::DEFAULT_PRIORITY,
        })
    }

    fn load_user_image(space: &mut UserSpace, elf: ElfFile, stack_top: usize) -> Option<usize> {
        const PAGE_MASK: usize = PAGE_SIZE - 1;
        let mut max_end_va: usize = 0;

        // 遍历 ELF 的所有程序段，只处理 LOAD 类型的段
        for program in elf.program_iter() {
            if !matches!(program.get_type(), Ok(program::Type::Load)) {
                continue;
            }

            let off_file = program.offset() as usize;     // 段在文件中的偏移
            let len_file = program.file_size() as usize;  // 文件中的数据长度
            let off_mem = program.virtual_addr() as usize; // 虚拟地址起始
            let end_mem = off_mem.checked_add(program.mem_size() as usize)?;
            if off_file & PAGE_MASK != off_mem & PAGE_MASK || len_file > end_mem - off_mem {
                return None;
            }

            // 记录最高虚拟地址（用于确定堆底位置）
            if end_mem > max_end_va {
                max_end_va = end_mem;
            }

            // 根据 ELF 段的权限标志设置页表项权限
            // U: 用户态可访问（必须设置）
            // X/W/R: 可执行/可写/可读
            // V: 有效位
            let mut flags: [u8; 5] = *b"U___V";
            if program.flags().is_execute() {
                flags[1] = b'X';
            }
            if program.flags().is_write() {
                flags[2] = b'W';
            }
            if program.flags().is_read() {
                flags[3] = b'R';
            }
            let flags = parse_flags(core::str::from_utf8(&flags).ok()?).ok()?;
            let stack_base = stack_top - 2 * PAGE_SIZE;
            if end_mem > stack_base {
                return None;
            }
            let pages = VAddr::new(off_mem).floor()..VAddr::new(end_mem).ceil();
            Self::map_pages(space, pages, flags)?;
            let mut data = elf.input.get(off_file..off_file.checked_add(len_file)?)?;
            let mut address = off_mem;
            while !data.is_empty() {
                let va = VAddr::new(address);
                let count = data.len().min(PAGE_SIZE - va.offset());
                let target = space.translate::<u8>(va, VmFlags::VALID)?;
                // SAFETY: 每次最多写到目标页结尾，且 ELF 数据与新分配的物理页不重叠。
                unsafe { core::ptr::copy_nonoverlapping(data.as_ptr(), target.as_ptr(), count) };
                data = &data[count..];
                address += count;
            }
        }

        let stack = VAddr::new(stack_top - 2 * PAGE_SIZE).floor()..VAddr::new(stack_top).floor();
        Self::map_pages(space, stack, build_flags("U_WRV"))?;
        Some(VAddr::<Sv39>::new(max_end_va).ceil().base().val())
    }

    /// 回收已退出进程的用户物理页和页表。
    pub fn release(self) {
        Self::release_space(self.address_space);
    }

    fn release_space(mut space: UserSpace) {
        while let Some(range) = space.areas.last().cloned() {
            space.unmap_and_reclaim(range, Sv39Manager::OWNED);
        }
        // 传送门由内核持有，不在 areas 中；此处只回收进程自己的根页表。
        space.release_root();
    }

    fn page_range(addr: usize, len: usize) -> Option<Range<VPN<Sv39>>> {
        let start = VAddr::<Sv39>::new(addr);
        if start.val() != addr || start.offset() != 0 {
            return None;
        }
        if len == 0 {
            return Some(start.floor()..start.floor());
        }
        let last = addr.checked_add(len - 1)?;
        let end = VAddr::<Sv39>::new(last);
        if end.val() != last || (addr as isize).is_negative() != (last as isize).is_negative() {
            return None;
        }
        // 最高根页表项与内核共享，用户映射不可修改其子树。
        if end.floor().index_in(Sv39::MAX_LEVEL) == VPN::<Sv39>::MAX.index_in(Sv39::MAX_LEVEL) {
            return None;
        }
        Some(start.floor()..end.floor() + 1)
    }

    /// 为一段用户虚拟地址分配可独立回收的匿名页。
    pub fn map_anonymous(&mut self, addr: usize, len: usize, prot: i32) -> Option<()> {
        let range = Self::page_range(addr, len)?;
        if !(1..=7).contains(&prot) {
            return None;
        }
        if range.is_empty() {
            return Some(());
        }
        if self.overlaps_mapping(&range) {
            return None;
        }
        // prot 的 R/W/X 位对应 PTE 的第 1–3 位。
        let flags = build_flags("UV") | unsafe { VmFlags::from_raw((prot as usize) << 1) };
        Self::map_pages(&mut self.address_space, range, flags)
    }

    fn map_pages(space: &mut UserSpace, range: Range<VPN<Sv39>>, flags: VmFlags<Sv39>) -> Option<()> {
        let mut vpn = range.start;
        while vpn < range.end {
            if !space.try_map_page(vpn, flags) {
                space.unmap_and_reclaim(range.start..vpn, Sv39Manager::OWNED);
                return None;
            }
            vpn += 1;
        }
        Some(())
    }

    fn overlaps_mapping(&self, range: &Range<VPN<Sv39>>) -> bool {
        self.address_space
            .areas
            .iter()
            .any(|area| area.start < range.end && range.start < area.end)
    }

    /// 撤销已映射的用户区间，并归还其中独立分配的物理页。
    pub fn unmap(&mut self, addr: usize, len: usize) -> Option<()> {
        let range = Self::page_range(addr, len)?;
        if range.is_empty() {
            return Some(());
        }
        for page in range.start.val()..range.end.val() {
            self.address_space.translate::<u8>(VPN::new(page).base(), build_flags("UV"))?;
        }
        self.address_space
            .unmap_and_reclaim(range, Sv39Manager::OWNED)
            .then_some(())
    }

    /// 修改程序 break 位置（实现 sbrk 系统调用）
    ///
    /// - `size > 0`：扩展堆，必要时映射新的物理页面
    /// - `size < 0`：收缩堆，必要时取消映射物理页面
    /// - `size == 0`：返回当前堆顶地址
    /// - 返回旧的 break 地址，失败返回 None
    pub fn change_program_brk(&mut self, size: isize) -> Option<usize> {
        let old_brk = self.program_brk;
        let new_brk = old_brk.checked_add_signed(size)?;
        if new_brk < self.heap_bottom || new_brk > (1 << 38) - 2 * PAGE_SIZE {
            return None;
        }

        // 计算旧/新 break 所在页的上界（向上对齐到页边界）
        let old_brk_ceil = VAddr::<Sv39>::new(old_brk).ceil();
        let new_brk_ceil = VAddr::<Sv39>::new(new_brk).ceil();

        if size > 0 {
            // 扩展堆：映射新页面
            if new_brk_ceil.val() > old_brk_ceil.val() {
                let range = old_brk_ceil..new_brk_ceil;
                if self.overlaps_mapping(&range) {
                    return None;
                }
                Self::map_pages(&mut self.address_space, range, build_flags("U_WRV"))?;
            }
        } else if size < 0 {
            // 收缩堆：取消映射多余页面
            if old_brk_ceil.val() > new_brk_ceil.val() {
                self.address_space
                    .unmap_and_reclaim(new_brk_ceil..old_brk_ceil, Sv39Manager::OWNED)
                    .then_some(())?;
            }
        }

        self.program_brk = new_brk;
        Some(old_brk)
    }
}
