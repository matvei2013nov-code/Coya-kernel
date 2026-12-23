//! Базовый фреймворк драйверов

use alloc::boxed::Box;
use alloc::vec::Vec;
use super::Driver;

pub struct DriverRegistry {
    drivers: Vec<Box<dyn Driver>>,
}

impl DriverRegistry {
    pub fn new() -> Self {
        Self {
            drivers: Vec::new(),
        }
    }
    
    pub fn register(&mut self, driver: Box<dyn Driver>) {
        log::info!("🔌 Регистрация драйвера: {}", driver.name());
        self.drivers.push(driver);
    }
    
    pub fn init_all(&mut self) {
        for driver in &mut self.drivers {
            if let Err(e) = driver.init() {
                log::error!("Ошибка инициализации {}: {}", driver.name(), e);
            }
        }
    }
}