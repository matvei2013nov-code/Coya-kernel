//! Загрузчик приложений

use alloc::string::String;
use alloc::vec::Vec;

pub struct AppLoader {
    loaded_apps: Vec<String>,
}

impl AppLoader {
    pub fn new() -> Self {
        Self {
            loaded_apps: Vec::new(),
        }
    }
    
    pub fn load(&mut self, path: &str) -> crate::KernelResult<()> {
        log::info!("📦 Загрузка приложения: {}", path);
        self.loaded_apps.push(path.to_string());
        Ok(())
    }
    
    pub fn is_loaded(&self, path: &str) -> bool {
        self.loaded_apps.contains(&path.to_string())
    }
}