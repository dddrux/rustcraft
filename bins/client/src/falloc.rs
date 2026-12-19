//! Alocador global próprio (só mmap anônimo RW): evita o malloc do musl (brk + mprotect em PROT_NONE), que quebra no Ferrix.
//! Classes de potência de 2 (16 B..32 KiB) em blocos de 1 MiB, com lista livre; acima disso, mmap/munmap direto.
use std::{alloc::{GlobalAlloc, Layout}, cell::UnsafeCell, ffi::c_void, sync::atomic::{AtomicBool, Ordering}};

extern "C" {
    fn mmap(a: *mut c_void, len: usize, prot: i32, flags: i32, fd: i32, off: i64) -> *mut c_void;
    fn munmap(a: *mut c_void, len: usize) -> i32;
}
const BIG: usize = 32 * 1024; const CHUNK: usize = 1 << 20; const PAGE: usize = 4096;

struct St { free: [*mut u8; 12], cur: usize, end: usize }
pub struct FAlloc { st: UnsafeCell<St>, lock: AtomicBool }
unsafe impl Sync for FAlloc {}
impl FAlloc { pub const fn new() -> Self { Self { st: UnsafeCell::new(St { free: [std::ptr::null_mut(); 12], cur: 0, end: 0 }), lock: AtomicBool::new(false) } } }

unsafe fn map(len: usize) -> *mut u8 {
    let p = mmap(std::ptr::null_mut(), len, 3, 0x22, -1, 0);
    if p as isize == -1 { std::ptr::null_mut() } else { p as *mut u8 }
}
fn size_of(l: &Layout) -> usize { l.size().max(l.align()).max(16) }
fn class(sz: usize) -> usize { (sz.next_power_of_two().trailing_zeros() - 4) as usize }

unsafe impl GlobalAlloc for FAlloc {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        let sz = size_of(&l);
        if sz > BIG { return if l.align() > PAGE { std::ptr::null_mut() } else { map((sz + PAGE - 1) & !(PAGE - 1)) } }
        let (i, cs) = (class(sz), sz.next_power_of_two());
        while self.lock.swap(true, Ordering::Acquire) { std::thread::yield_now() }
        let s = &mut *self.st.get();
        let p = if !s.free[i].is_null() { let p = s.free[i]; s.free[i] = *(p as *mut *mut u8); std::ptr::write_bytes(p, 0, cs); p }
        else {
            let mut a = (s.cur + cs - 1) & !(cs - 1);
            if s.cur == 0 || a + cs > s.end { let c = map(CHUNK); if c.is_null() { self.lock.store(false, Ordering::Release); return c } s.cur = c as usize; s.end = s.cur + CHUNK; a = s.cur }   // mmap já devolve páginas zeradas
            s.cur = a + cs; a as *mut u8
        };
        self.lock.store(false, Ordering::Release); p
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        let sz = size_of(&l);
        if sz > BIG { munmap(p as *mut c_void, (sz + PAGE - 1) & !(PAGE - 1)); return }
        let i = class(sz);
        while self.lock.swap(true, Ordering::Acquire) { std::thread::yield_now() }
        let s = &mut *self.st.get(); *(p as *mut *mut u8) = s.free[i]; s.free[i] = p;
        self.lock.store(false, Ordering::Release);
    }
    // alloc já devolve memória zerada (mmap novo ou bloco reciclado zerado em alloc)
    unsafe fn alloc_zeroed(&self, l: Layout) -> *mut u8 { self.alloc(l) }
}
