//! Superfície Vulkan no Linux/BSD: VK_KHR_xcb_surface sobre a janela X11 já criada por `x11.rs` (libxcb por dlopen, 2ª conexão; sem libs = sem Vulkan).
use std::ffi::{c_char, c_int, c_void, CString};
#[link(name = "dl")] extern "C" { fn dlopen(f: *const c_char, flag: c_int) -> *mut c_void; fn dlsym(h: *mut c_void, s: *const c_char) -> *mut c_void; }
#[repr(C)] struct XcbInfo { s_type: u32, next: *const c_void, flags: u32, conn: *mut c_void, window: u32 }

/// `gipa` = vkGetInstanceProcAddr. Retorna o VkSurfaceKHR (0 = falhou).
pub fn xcb_surface(instance: usize, gipa: *const c_void, window: u32) -> u64 { unsafe {
    let (n0, n1, n2) = (CString::new("libxcb.so.1").unwrap(), CString::new("xcb_connect").unwrap(), CString::new("vkCreateXcbSurfaceKHR").unwrap());
    let lib = dlopen(n0.as_ptr(), 2); if lib.is_null() { return 0 }
    let c = dlsym(lib, n1.as_ptr()); if c.is_null() { return 0 }
    let mut scr: c_int = 0;
    let conn = std::mem::transmute::<_, unsafe extern "C" fn(*const c_char, *mut c_int) -> *mut c_void>(c)(std::ptr::null(), &mut scr);   // fica aberta até o fim do processo
    if conn.is_null() { return 0 }
    let g = std::mem::transmute::<_, unsafe extern "C" fn(usize, *const c_char) -> *const c_void>(gipa);
    let f = g(instance, n2.as_ptr()); if f.is_null() { return 0 }
    let (info, mut out) = (XcbInfo { s_type: 1000005000, next: std::ptr::null(), flags: 0, conn, window }, 0u64);
    let r = std::mem::transmute::<_, unsafe extern "C" fn(usize, *const XcbInfo, *const c_void, *mut u64) -> i32>(f)(instance, &info, std::ptr::null(), &mut out);
    if r == 0 { out } else { 0 }
} }
