use core::ptr::{read_volatile, write_volatile};

// Bellek adresleri
pub const KERNEL_START: usize = 0x80000;
pub const KERNEL_STACK: usize = 0x80000;
pub const HEAP_START: usize = 0x100000;
pub const HEAP_SIZE: usize = 0x1000000; // 16MB

// Sayfa boyutu
pub const PAGE_SIZE: usize = 4096;

/// Bellek bölgesi yapısı
#[derive(Debug, Clone, Copy)]
pub struct MemoryRegion {
    pub start: usize,
    pub size: usize,
}

impl MemoryRegion {
    pub const fn new(start: usize, size: usize) -> Self {
        Self { start, size }
    }
    
    pub fn end(&self) -> usize {
        self.start + self.size
    }
    
    pub fn contains(&self, addr: usize) -> bool {
        addr >= self.start && addr < self.end()
    }
}

/// Basit bump allocator
pub struct BumpAllocator {
    heap_start: usize,
    heap_end: usize,
    next: usize,
}

impl BumpAllocator {
    pub const fn new() -> Self {
        Self {
            heap_start: 0,
            heap_end: 0,
            next: 0,
        }
    }
    
    pub unsafe fn init(&mut self, heap_start: usize, heap_size: usize) {
        self.heap_start = heap_start;
        self.heap_end = heap_start + heap_size;
        self.next = heap_start;
    }
    
    pub fn alloc(&mut self, size: usize, align: usize) -> Option<*mut u8> {
        // Hizalama
        let alloc_start = align_up(self.next, align);
        let alloc_end = alloc_start.checked_add(size)?;
        
        if alloc_end > self.heap_end {
            return None; // Bellek doldu
        }
        
        self.next = alloc_end;
        Some(alloc_start as *mut u8)
    }
}

/// Global allocator
static mut ALLOCATOR: BumpAllocator = BumpAllocator::new();

/// Bellek yöneticisini başlat
pub fn init() {
    unsafe {
        ALLOCATOR.init(HEAP_START, HEAP_SIZE);
    }
}

/// Bellek ayır
pub fn allocate(size: usize, align: usize) -> Option<*mut u8> {
    unsafe { ALLOCATOR.alloc(size, align) }
}

/// Adresi yukarı hizala
fn align_up(addr: usize, align: usize) -> usize {
    (addr + align - 1) & !(align - 1)
}

/// Belleği sıfırla
pub unsafe fn zero_memory(ptr: *mut u8, size: usize) {
    for i in 0..size {
        write_volatile(ptr.add(i), 0);
    }
}

/// Belleği kopyala
pub unsafe fn copy_memory(src: *const u8, dst: *mut u8, size: usize) {
    for i in 0..size {
        let byte = read_volatile(src.add(i));
        write_volatile(dst.add(i), byte);
    }
}

/// Bellek bölgelerini karşılaştır
pub unsafe fn compare_memory(a: *const u8, b: *const u8, size: usize) -> bool {
    for i in 0..size {
        if read_volatile(a.add(i)) != read_volatile(b.add(i)) {
            return false;
        }
    }
    true
}

// MMU (Memory Management Unit) için temel yapılar
#[repr(C, align(4096))]
pub struct PageTable {
    entries: [u64; 512],
}

impl PageTable {
    pub const fn new() -> Self {
        Self {
            entries: [0; 512],
        }
    }
    
    pub fn zero(&mut self) {
        for entry in self.entries.iter_mut() {
            *entry = 0;
        }
    }
}

static mut KERNEL_PAGE_TABLE: PageTable = PageTable::new();

/// Sayfa tablosunu başlat (şimdilik basit identity mapping)
pub fn init_page_table() {
    unsafe {
        KERNEL_PAGE_TABLE.zero();
        // TODO: Sayfa tablosu girdilerini ayarla
    }
}