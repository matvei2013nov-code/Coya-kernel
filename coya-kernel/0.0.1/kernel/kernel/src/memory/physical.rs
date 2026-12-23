//! Physical memory manager (bitmap allocator)

use spin::Mutex;

const PAGE_SIZE: usize = 4096;
const MAX_PAGES: usize = 65536;

pub struct PhysicalMemoryManager {
    bitmap: [u64; (MAX_PAGES + 63) / 64],
    total_pages: usize,
    free_pages: usize,
}

static GLOBAL_PMM: Mutex<Option<PhysicalMemoryManager>> = Mutex::new(None);

impl PhysicalMemoryManager {
    pub const fn new() -> Self {
        Self {
            bitmap: [0; (MAX_PAGES + 63) / 64],
            total_pages: 0,
            free_pages: 0,
        }
    }
    
    pub fn global() -> &'static Mutex<Option<Self>> {
        &GLOBAL_PMM
    }
    
    pub fn init(&mut self, total_memory: usize) {
        self.total_pages = total_memory / PAGE_SIZE;
        self.free_pages = self.total_pages;
    }
    
    pub fn allocate_pages(&mut self, count: usize) -> Option<usize> {
        if count == 0 || count > self.free_pages {
            return None;
        }
        
        for start in 0..=(self.total_pages - count) {
            if self.is_range_free(start, count) {
                self.mark_range_used(start, count);
                self.free_pages -= count;
                return Some(start * PAGE_SIZE);
            }
        }
        
        None
    }
    
    pub fn free_pages(&mut self, addr: usize, count: usize) {
        let start = addr / PAGE_SIZE;
        self.mark_range_free(start, count);
        self.free_pages += count;
    }
    
    pub fn total_pages(&self) -> usize {
        self.total_pages
    }
    
    pub fn free_pages_count(&self) -> usize {
        self.free_pages
    }
    
    fn is_range_free(&self, start: usize, count: usize) -> bool {
        for i in 0..count {
            let bit = start + i;
            let word = bit / 64;
            let offset = bit % 64;
            if (self.bitmap[word] & (1 << offset)) != 0 {
                return false;
            }
        }
        true
    }
    
    fn mark_range_used(&mut self, start: usize, count: usize) {
        for i in 0..count {
            let bit = start + i;
            let word = bit / 64;
            let offset = bit % 64;
            self.bitmap[word] |= 1 << offset;
        }
    }
    
    fn mark_range_free(&mut self, start: usize, count: usize) {
        for i in 0..count {
            let bit = start + i;
            let word = bit / 64;
            let offset = bit % 64;
            self.bitmap[word] &= !(1 << offset);
        }
    }
}