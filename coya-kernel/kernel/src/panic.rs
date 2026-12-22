//! Обработчик паник ядра

use core::panic::PanicInfo;

/// Глобальный обработчик паник
pub fn kernel_panic(info: &PanicInfo) -> ! {
    // Логирование паники
    #[cfg(feature = "logging")]
    {
        if let Some(location) = info.location() {
            log::error!(
                "PANIC at {}:{}:{} - {}",
                location.file(),
                location.line(),
                location.column(),
                info.message()
            );
        }
    }
    
    // Бесконечный цикл — ядро остановлено
    loop {
        core::hint::spin_loop();
    }
}