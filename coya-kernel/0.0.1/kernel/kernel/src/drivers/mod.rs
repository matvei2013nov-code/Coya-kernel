//! Фреймворк драйверов

pub mod framework;

pub trait Driver {
    fn name(&self) -> &str;
    fn init(&mut self) -> crate::KernelResult<()>;
    fn shutdown(&mut self);
}