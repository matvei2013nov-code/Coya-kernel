//! Task scheduler

mod task;

pub use task::{Task, TaskState, TaskId};

use alloc::collections::VecDeque;
use spin::Mutex;

pub struct Scheduler {
    ready_queue: Mutex<VecDeque<Task>>,
    current_task: Mutex<Option<TaskId>>,
    tick_count: Mutex<u64>,
}

impl Scheduler {
    pub const fn new() -> Self {
        Self {
            ready_queue: Mutex::new(VecDeque::new()),
            current_task: Mutex::new(None),
            tick_count: Mutex::new(0),
        }
    }
    
    pub fn init(&self) {
        log::info!("Scheduler initialized");
    }
    
    pub fn spawn(&self, task: Task) -> TaskId {
        let id = task.id;
        self.ready_queue.lock().push_back(task);
        id
    }
    
    pub fn tick(&self) {
        *self.tick_count.lock() += 1;
        
        let mut queue = self.ready_queue.lock();
        if let Some(mut task) = queue.pop_front() {
            *self.current_task.lock() = Some(task.id);
            task.execute();
            
            if task.state == TaskState::Ready {
                queue.push_back(task);
            }
        }
    }
    
    pub fn current_task(&self) -> Option<TaskId> {
        *self.current_task.lock()
    }
}

impl Default for Scheduler {
    fn default() -> Self {
        Self::new()
    }
}