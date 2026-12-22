//! Задачи планировщика

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TaskId(pub u64);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TaskState {
    Ready,
    Running,
    Blocked,
    Terminated,
}

pub struct Task {
    pub id: TaskId,
    pub state: TaskState,
    pub priority: u8,
    pub entry_point: usize,
    pub stack_pointer: usize,
}

impl Task {
    pub fn new(id: TaskId, entry_point: usize) -> Self {
        Self {
            id,
            state: TaskState::Ready,
            priority: 128,
            entry_point,
            stack_pointer: 0,
        }
    }
    
    pub fn execute(&mut self) {
        self.state = TaskState::Terminated;
    }
}