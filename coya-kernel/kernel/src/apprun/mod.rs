//! Application launcher

mod loader;

pub use loader::AppLoader;

use alloc::string::String;

pub struct AppRun {
    loader: AppLoader,
}

impl AppRun {
    pub fn new() -> Self {
        Self {
            loader: AppLoader::new(),
        }
    }
    
    pub fn init(&mut self) {
        log::info!("AppRun initialized");
    }
    
    pub fn process_queue(&mut self) {}
    
    pub fn launch(path: &str) -> crate::KernelResult<()> {
        let ext = path.rsplit('.').next().unwrap_or("");
        
        match ext {
            "coya" => Self::launch_coya(path),
            "exe" => Self::launch_windows(path),
            "apk" => Self::launch_android(path),
            _ => Err(crate::KernelError::LoadError(
                alloc::format!("Unknown format: {}", ext)
            )),
        }
    }
    
    fn launch_coya(path: &str) -> crate::KernelResult<()> {
        log::info!("Launching Coya app: {}", path);
        Ok(())
    }
    
    fn launch_windows(path: &str) -> crate::KernelResult<()> {
        log::info!("Launching Windows app: {}", path);
        Ok(())
    }
    
    fn launch_android(path: &str) -> crate::KernelResult<()> {
        log::info!("Launching Android app: {}", path);
        Ok(())
    }
}

impl Default for AppRun {
    fn default() -> Self {
        Self::new()
    }
}