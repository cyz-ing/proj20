//! 处理器管理模块
//!
//! 与第五章完全相同：PROCESSOR 全局管理器 + ProcManager 进程管理器。
//! 使用 Stride 调度，在累计 stride 相同时按入队顺序选取。
//!
//! 教程阅读建议：
//!
//! - 先看 `Processor`：理解为何用 `UnsafeCell` 承载全局可变状态；
//! - 再看 `ProcManager`：把握“实体管理(Manage) + 调度队列(Schedule)”分层。

use crate::process::Process;
use alloc::collections::{BTreeMap, VecDeque};
use core::cell::UnsafeCell;
use tg_task_manage::{Manage, PManager, ProcId, Schedule};

/// 处理器全局管理器
pub struct Processor {
    inner: UnsafeCell<PManager<Process, ProcManager>>,
}

unsafe impl Sync for Processor {}

impl Processor {
    /// 创建新的处理器管理器
    pub const fn new() -> Self {
        Self {
            inner: UnsafeCell::new(PManager::new()),
        }
    }

    /// 获取内部 PManager 的可变引用
    #[inline]
    pub fn get_mut(&self) -> &mut PManager<Process, ProcManager> {
        unsafe { &mut (*self.inner.get()) }
    }
}

/// 全局处理器管理器实例
pub static PROCESSOR: Processor = Processor::new();

/// 进程管理器
pub struct ProcManager {
    /// 所有进程实体的映射表
    tasks: BTreeMap<ProcId, Process>,
    /// 就绪队列
    ready_queue: VecDeque<ProcId>,
}

impl ProcManager {
    /// 创建新的进程管理器
    pub fn new() -> Self {
        Self {
            tasks: BTreeMap::new(),
            ready_queue: VecDeque::new(),
        }
    }
}

impl Manage<Process, ProcId> for ProcManager {
    /// 插入新进程
    #[inline]
    fn insert(&mut self, id: ProcId, task: Process) {
        self.tasks.insert(id, task);
    }
    /// 根据 PID 获取进程
    #[inline]
    fn get_mut(&mut self, id: ProcId) -> Option<&mut Process> {
        self.tasks.get_mut(&id)
    }
    /// 删除进程
    #[inline]
    fn delete(&mut self, id: ProcId) {
        if let Some(process) = self.tasks.remove(&id) {
            process.release();
        }
    }
}

impl Schedule<ProcId> for ProcManager {
    /// 加入就绪队列尾部
    fn add(&mut self, id: ProcId) {
        self.ready_queue.push_back(id);
    }
    /// 取出累计 stride 最小的就绪进程并增加其步长。
    fn fetch(&mut self) -> Option<ProcId> {
        const BIG_STRIDE: u128 = 1 << 63;
        let (index, _) = self.ready_queue
            .iter()
            .enumerate()
            .min_by_key(|(_, id)| self.tasks[id].stride)?;
        let id = self.ready_queue.remove(index).unwrap();
        let process = self.tasks.get_mut(&id).unwrap();
        process.stride += BIG_STRIDE / process.priority as u128;
        Some(id)
    }
}
