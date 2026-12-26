//! Carregamento dinâmico de bibliotecas (libvulkan sem linkar). Linux/BSD/Android: dlopen · Windows: LoadLibrary.
use std::ffi::{c_char, c_void, CString};
#[cfg(unix)] #[link(name = "dl")] extern "C" { fn dlopen(f: *const c_char, flag: i32) -> *mut c_void; fn dlsym(h: *mut c_void, s: *const c_char) -> *mut c_void; }
#[cfg(windows)] #[link(name = "kernel32")] extern "system" { fn LoadLibraryA(n: *const c_char) -> *mut c_void; fn GetProcAddress(h: *mut c_void, n: *const c_char) -> *mut c_void; }
/// Primeira biblioteca que abrir entre `names`.
#[cfg(target_arch = "wasm32")] pub fn open(_: &[&str]) -> Option<usize> { None }
#[cfg(target_arch = "wasm32")] pub fn sym(_: usize, _: &str) -> *const c_void { std::ptr::null() }
#[cfg(not(target_arch = "wasm32"))] pub fn open(names: &[&str]) -> Option<usize> { names.iter().find_map(|n| {
    let c = CString::new(*n).ok()?;
    #[cfg(unix)] let h = unsafe { dlopen(c.as_ptr(), 2) };
    #[cfg(windows)] let h = unsafe { LoadLibraryA(c.as_ptr()) };
    if h.is_null() { None } else { Some(h as usize) } }) }
#[cfg(not(target_arch = "wasm32"))] pub fn sym(lib: usize, name: &str) -> *const c_void {
    let c = CString::new(name).unwrap();
    #[cfg(unix)] unsafe { dlsym(lib as *mut c_void, c.as_ptr()) as *const c_void }
    #[cfg(windows)] unsafe { GetProcAddress(lib as *mut c_void, c.as_ptr()) as *const c_void }
}
