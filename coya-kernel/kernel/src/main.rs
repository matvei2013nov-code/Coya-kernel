#![no_std]
#![no_main]

use coya_kernel::prelude::*;
use coya_kernel::{Kernel, KernelError};

static mut KERNEL_INSTANCE: Option<Kernel> = None;

#[no_mangle]
pub extern "C" fn _start() -> ! {
    unsafe {
        KERNEL_INSTANCE = Some(Kernel::new());
        let kernel = KERNEL_INSTANCE.as_mut().unwrap();
        
        kernel.init();
        
        match kernel.load_os() {
            Ok(()) => log::info!("OS loaded successfully"),
            Err(e) => log::error!("OS load failed: {}", e),
        }
        
        kernel.run();
    }
}

#[panic_handler]
fn panic(info: &core::panic::PanicInfo) -> ! {
    log::error!("KERNEL PANIC: {:?}", info);
    loop {
        core::hint::spin_loop();
    }
}

#[alloc_error_handler]
fn alloc_error(layout: core::alloc::Layout) -> ! {
    panic!("Allocation error: {:?}", layout);
}