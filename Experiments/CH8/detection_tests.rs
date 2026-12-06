extern crate alloc;
extern crate tg_rcore_tutorial_task_manage as tg_task_manage;

#[path = "../../tg-rcore-tutorial-ch8/src/deadlock.rs"]
mod deadlock;

use deadlock::Resources;
use tg_task_manage::ThreadId;

#[test]
fn rejects_cycle_without_changing_the_waiting_queue() {
    let (first, second) = (ThreadId::new(), ThreadId::new());
    let mut resources = Resources::default();
    resources.create(0, 1);
    resources.create(1, 1);
    resources.acquire(first, 0, true);
    resources.acquire(second, 1, true);
    assert!(!resources.would_deadlock(first, 1));
    resources.acquire(first, 1, false);
    assert!(resources.would_deadlock(second, 0));
    resources.release(second, 1, Some(first));
    assert!(resources.owns(first, 1));
    assert!(resources.would_deadlock(first, 1));
    resources.release(first, 1, None);
    resources.release(first, 0, None);
    assert!(!resources.would_deadlock(second, 0));
}

#[test]
fn accepts_signals_created_by_a_thread_without_a_permit() {
    let (consumer, producer) = (ThreadId::new(), ThreadId::new());
    let mut resources = Resources::default();
    resources.create(0, 0);
    assert!(!resources.would_deadlock(consumer, 0));
    resources.acquire(consumer, 0, false);
    resources.release(producer, 0, Some(consumer));
    assert!(resources.owns(consumer, 0));
    assert!(resources.would_deadlock(consumer, 0));
    resources.forget(consumer);
    resources.release(producer, 0, None);
    assert!(!resources.would_deadlock(producer, 0));
}

#[test]
fn reduces_multiple_units_through_a_runnable_holder() {
    let (first, second, runnable) = (ThreadId::new(), ThreadId::new(), ThreadId::new());
    let mut resources = Resources::default();
    resources.create(0, 2);
    resources.create(1, 1);
    resources.acquire(first, 0, true);
    resources.acquire(runnable, 0, true);
    resources.acquire(second, 1, true);
    resources.acquire(first, 1, false);
    assert!(!resources.would_deadlock(second, 0));
}
