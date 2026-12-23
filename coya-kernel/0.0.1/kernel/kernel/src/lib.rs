//! # ЦОЯ — Центральное Операционное Ядро
//!
//! Production-ready exokernel written in Rust.
//!
//! ## Architecture
//!
//! - Capability-based security
//! - Zero-Copy IPC
//! - Multi-architecture support (x86_64, AArch64, RISC-V)
//! - Manifest-driven OS loading (start.po)

#![no_std]
#![cfg_attr(not(test), no_main)]
#![feature(alloc_error_handler)]
#![deny(unsafe_op_in_unsafe_fn)]
#![warn(missing_docs)]

extern crate alloc;

#[cfg(test)]
extern crate std;

pub mod allocator;
pub mod apprun;
pub mod arch;
pub mod capabilities;
pub mod drivers;
pub mod ipc;
pub mod manifest;
pub mod memory;
pub mod panic;
pub mod scheduler;

pub mod prelude {
    pub use crate::capabilities::{Capability, Permissions, ResourceType};
    pub use crate::memory::{allocate_pages, free_pages};
    pub use crate::manifest::Manifest;
    pub use alloc::string::String;
    pub use alloc::vec::Vec;
}

pub const KERNEL_VERSION: &str = env!("CARGO_PKG_VERSION");
pub const KERNEL_NAME: &str = "COYA";
pub const KERNEL_BUILD_DATE: &str = env!("BUILD_DATE");

pub type KernelResult<T> = Result<T, KernelError>;

#[derive(Debug, Clone)]
pub enum KernelError {
    OutOfMemory,
    PermissionDenied,
    ResourceNotFound,
    InvalidCapability,
    ManifestParseError(String),
    FileNotFound(String),
    LoadError(String),
    Internal(String),
}

impl core::fmt::Display for KernelError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::OutOfMemory => write!(f, "Out of memory"),
            Self::PermissionDenied => write!(f, "Permission denied"),
            Self::ResourceNotFound => write!(f, "Resource not found"),
            Self::InvalidCapability => write!(f, "Invalid capability"),
            Self::ManifestParseError(msg) => write!(f, "Manifest parse error: {}", msg),
            Self::FileNotFound(path) => write!(f, "File not found: {}", path),
            Self::LoadError(msg) => write!(f, "Load error: {}", msg),
            Self::Internal(msg) => write!(f, "Internal error: {}", msg),
        }
    }
}

#[derive(Debug, Clone)]
pub struct SystemInfo {
    pub kernel_version: String,
    pub architecture: String,
    pub total_memory: usize,
    pub free_memory: usize,
    pub cpu_count: usize,
    pub uptime_ms: u64,
}

impl SystemInfo {
    pub fn current() -> Self {
        Self {
            kernel_version: KERNEL_VERSION.to_string(),
            architecture: arch::ARCH_NAME.to_string(),
            total_memory: memory::total_memory(),
            free_memory: memory::free_memory(),
            cpu_count: arch::cpu_count(),
            uptime_ms: arch::uptime_ms(),
        }
    }
}