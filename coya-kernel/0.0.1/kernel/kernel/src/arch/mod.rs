//! Архитектурно-зависимый код

#[cfg(arch_aarch64)]
pub mod aarch64;

pub const ARCH_NAME: &str = if cfg!(arch_aarch64) {
    "aarch64"
} else if cfg!(arch_x86_64) {
    "x86_64"
} else {
    "unknown"
};

pub fn cpu_count() -> usize {
    1
}

pub fn uptime_ms() -> u64 {
    0
}