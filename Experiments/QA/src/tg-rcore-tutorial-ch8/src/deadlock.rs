use alloc::{
    collections::{BTreeMap, BTreeSet},
    vec::Vec,
};
use tg_task_manage::ThreadId;

pub(crate) const DEADLOCK: isize = -0xdead;
pub(crate) const BLOCKED: isize = isize::MIN;

#[derive(Default)]
pub(crate) struct Resources {
    available: Vec<usize>,
    held: BTreeMap<ThreadId, BTreeMap<usize, usize>>,
    waiting: BTreeMap<ThreadId, usize>,
}

impl Resources {
    pub(crate) fn create(&mut self, id: usize, available: usize) {
        if id == self.available.len() {
            self.available.push(available);
        } else {
            self.available[id] = available;
        }
    }

    pub(crate) fn would_deadlock(&self, tid: ThreadId, resource: usize) -> bool {
        if self.available[resource] > 0 {
            return false;
        }
        let mut work = self.available.clone();
        let mut unfinished: BTreeSet<_> = self.held.keys().chain(self.waiting.keys()).copied().collect();
        unfinished.insert(tid);
        loop {
            let ready = unfinished.iter().copied().find(|&thread| {
                let need = if thread == tid { Some(resource) } else { self.waiting.get(&thread).copied() };
                need.is_none_or(|id| {
                    work[id] > 0
                        // A signal-only semaphore has no current owner to depend on.
                        || !self.held.values().any(|held| held.contains_key(&id))
                })
            });
            let Some(thread) = ready else {
                return true;
            };
            if thread == tid {
                return false;
            }
            unfinished.remove(&thread);
            if let Some(held) = self.held.get(&thread) {
                for (&id, &units) in held {
                    work[id] = work[id].saturating_add(units);
                }
            }
        }
    }

    pub(crate) fn acquire(&mut self, tid: ThreadId, id: usize, granted: bool) {
        if granted {
            self.available[id] -= 1;
            *self.held.entry(tid).or_default().entry(id).or_default() += 1;
        } else {
            self.waiting.insert(tid, id);
        }
    }

    pub(crate) fn owns(&self, tid: ThreadId, id: usize) -> bool {
        self.held.get(&tid).is_some_and(|held| held.contains_key(&id))
    }

    pub(crate) fn release(&mut self, tid: ThreadId, id: usize, next: Option<ThreadId>) {
        if let Some(held) = self.held.get_mut(&tid) {
            if let Some(units) = held.get_mut(&id) {
                *units -= 1;
                if *units == 0 {
                    held.remove(&id);
                }
            }
        }
        if let Some(next) = next {
            self.waiting.remove(&next);
            *self.held.entry(next).or_default().entry(id).or_default() += 1;
        } else {
            self.available[id] += 1;
        }
    }

    pub(crate) fn forget(&mut self, tid: ThreadId) {
        self.waiting.remove(&tid);
        self.held.remove(&tid);
    }
}
