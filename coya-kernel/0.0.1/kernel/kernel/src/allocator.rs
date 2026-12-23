//! Глобальный аллокатор ядра

use core::alloc::{GlobalAlloc, Layout};
use spin::Mutex;
use buddy_system_allocator::LockedHeap;

#[global_allocator]
static HEAP_ALLOCATOR: LockedHeap<32> = LockedHeap::empty();

/// Инициализация кучи ядра
pub fn init_heap(heap_start: usize, heap_size: usize) {
    unsafe {
        HEAP_ALLOCATOR.lock().init(heap_start, heap_size);
    }
}

/// Статистика аллокатора
pub fn heap_stats() -> (usize, usize) {
    let allocator = HEAP_ALLOCATOR.lock();
    (allocator.used(), allocator.total())
}