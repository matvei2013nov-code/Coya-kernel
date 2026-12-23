//! Токены capabilities

use alloc::string::String;
use bitflags::bitflags;

/// Уникальный ID capability
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct CapabilityId(pub u64);

/// Тип ресурса
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ResourceType {
    Memory,
    Framebuffer,
    UART,
    Network,
    FileSystem,
    Device(u32),
}

bitflags! {
    /// Права доступа
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub struct Permissions: u32 {
        const READ = 0b0001;
        const WRITE = 0b0010;
        const EXECUTE = 0b0100;
        const DELEGATE = 0b1000;
        const ALL = Self::READ.bits() | Self::WRITE.bits() | Self::EXECUTE.bits() | Self::DELEGATE.bits();
    }
}

/// Capability токен
#[derive(Debug, Clone)]
pub struct Capability {
    pub id: CapabilityId,
    pub owner: u64,
    pub resource_type: ResourceType,
    pub resource_id: u64,
    pub permissions: Permissions,
    pub created_at: u64,
    pub expires_at: Option<u64>,
}

impl Capability {
    pub fn new(
        id: CapabilityId,
        owner: u64,
        resource_type: ResourceType,
        resource_id: u64,
        permissions: Permissions,
        expires_at: Option<u64>,
    ) -> Self {
        Self {
            id,
            owner,
            resource_type,
            resource_id,
            permissions,
            created_at: 0,
            expires_at,
        }
    }
    
    pub fn is_valid_at(&self, now: u64) -> bool {
        self.expires_at.map_or(true, |exp| now < exp)
    }
}