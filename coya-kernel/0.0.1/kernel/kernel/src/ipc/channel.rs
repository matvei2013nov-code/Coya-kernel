//! Каналы IPC

use alloc::collections::VecDeque;
use alloc::vec::Vec;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct ChannelId(pub u64);

#[derive(Debug, Clone)]
pub struct Message {
    pub sender: u64,
    pub receiver: u64,
    pub data: Vec<u8>,
    pub timestamp: u64,
}

impl Message {
    pub fn new(sender: u64, receiver: u64, data: Vec<u8>) -> Self {
        Self {
            sender,
            receiver,
            data,
            timestamp: 0,
        }
    }
}

pub struct Channel {
    pub id: ChannelId,
    sender: u64,
    receiver: u64,
    queue: VecDeque<Message>,
    capacity: usize,
}

impl Channel {
    pub fn new(id: ChannelId, sender: u64, receiver: u64, capacity: usize) -> Self {
        Self {
            id,
            sender,
            receiver,
            queue: VecDeque::with_capacity(capacity),
            capacity,
        }
    }
    
    pub fn send(&mut self, msg: Message) -> Result<(), &'static str> {
        if self.queue.len() >= self.capacity {
            return Err("Channel full");
        }
        self.queue.push_back(msg);
        Ok(())
    }
    
    pub fn receive(&mut self) -> Option<Message> {
        self.queue.pop_front()
    }
    
    pub fn is_empty(&self) -> bool {
        self.queue.is_empty()
    }
    
    pub fn len(&self) -> usize {
        self.queue.len()
    }
}