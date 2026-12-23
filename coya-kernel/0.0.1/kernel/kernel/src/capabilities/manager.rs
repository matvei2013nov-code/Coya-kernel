//! Capability manager

use alloc::collections::BTreeMap;
use alloc::sync::Arc;
use alloc::vec::Vec;
use spin::RwLock;
use core::sync::atomic::{AtomicU64, Ordering};
use super::token::{Capability, CapabilityId, Permissions, ResourceType};
use crate::KernelResult;
use crate::KernelError;

pub struct CapabilityManager {
    capabilities: RwLock<BTreeMap<CapabilityId, Arc<Capability>>>,
    next_id: AtomicU64,
}

impl CapabilityManager {
    pub const fn new() -> Self {
        Self {
            capabilities: RwLock::new(BTreeMap::new()),
            next_id: AtomicU64::new(1),
        }
    }
    
    pub fn grant(
        &self,
        owner: u64,
        resource_type: ResourceType,
        resource_id: u64,
        permissions: Permissions,
        expires_at: Option<u64>,
    ) -> KernelResult<CapabilityId> {
        let id = CapabilityId(self.next_id.fetch_add(1, Ordering::Relaxed));
        
        let cap = Arc::new(Capability::new(
            id, owner, resource_type, resource_id, permissions, expires_at,
        ));
        
        self.capabilities.write().insert(id, cap);
        Ok(id)
    }
    
    pub fn check(
        &self,
        owner: u64,
        resource_type: &ResourceType,
        resource_id: u64,
        required: Permissions,
    ) -> bool {
        let caps = self.capabilities.read();
        caps.values().any(|cap| {
            cap.owner == owner
                && cap.resource_type == *resource_type
                && cap.resource_id == resource_id
                && cap.permissions.contains(required)
        })
    }
    
    pub fn revoke(&self, id: CapabilityId) -> KernelResult<()> {
        if self.capabilities.write().remove(&id).is_some() {
            Ok(())
        } else {
            Err(KernelError::InvalidCapability)
        }
    }
    
    pub fn get_by_owner(&self, owner: u64) -> Vec<Arc<Capability>> {
        self.capabilities.read()
            .values()
            .filter(|cap| cap.owner == owner)
            .cloned()
            .collect()
    }
}

impl Default for CapabilityManager {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_grant_and_check() {
        let mgr = CapabilityManager::new();
        let id = mgr.grant(
            1, ResourceType::Memory, 0x1000,
            Permissions::READ | Permissions::WRITE, None,
        ).unwrap();
        
        assert!(mgr.check(1, &ResourceType::Memory, 0x1000, Permissions::READ));
        assert!(!mgr.check(2, &ResourceType::Memory, 0x1000, Permissions::READ));
    }
    
    #[test]
    fn test_revoke() {
        let mgr = CapabilityManager::new();
        let id = mgr.grant(
            1, ResourceType::Memory, 0x1000,
            Permissions::READ, None,
        ).unwrap();
        
        assert!(mgr.check(1, &ResourceType::Memory, 0x1000, Permissions::READ));
        mgr.revoke(id).unwrap();
        assert!(!mgr.check(1, &ResourceType::Memory, 0x1000, Permissions::READ));
    }
}