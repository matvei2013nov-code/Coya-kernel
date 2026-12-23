//! Inter-process communication

mod channel;

pub use channel::{Channel, ChannelId, Message};

use alloc::collections::BTreeMap;
use spin::Mutex;

pub struct IPCManager {
    channels: Mutex<BTreeMap<ChannelId, Channel>>,
    next_id: Mutex<u64>,
}

impl IPCManager {
    pub const fn new() -> Self {
        Self {
            channels: Mutex::new(BTreeMap::new()),
            next_id: Mutex::new(1),
        }
    }
    
    pub fn init(&self) {
        log::info!("IPC subsystem initialized");
    }
    
    pub fn create_channel(&self, sender: u64, receiver: u64, capacity: usize) -> ChannelId {
        let id = ChannelId(*self.next_id.lock());
        *self.next_id.lock() += 1;
        
        let channel = Channel::new(id, sender, receiver, capacity);
        self.channels.lock().insert(id, channel);
        id
    }
    
    pub fn send(&self, channel_id: ChannelId, message: Message) -> Result<(), &'static str> {
        let mut channels = self.channels.lock();
        if let Some(channel) = channels.get_mut(&channel_id) {
            channel.send(message)
        } else {
            Err("Channel not found")
        }
    }
    
    pub fn receive(&self, channel_id: ChannelId) -> Option<Message> {
        let mut channels = self.channels.lock();
        channels.get_mut(&channel_id)?.receive()
    }
}

impl Default for IPCManager {
    fn default() -> Self {
        Self::new()
    }
}