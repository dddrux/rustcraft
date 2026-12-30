//! JNI mínimo em Rust (Android): só o que a atualização precisa. Compila em qualquer alvo (não linka nada).
use std::{ffi::{c_char, c_void, CStr, CString}, sync::atomic::{AtomicUsize, Ordering::SeqCst}};

type P = *mut c_void;
static VM: AtomicUsize = AtomicUsize::new(0);
static ACT: AtomicUsize = AtomicUsize::new(0);

/// Guarda a JavaVM e o objeto da Activity (chamado na entrada do app).
pub fn init(vm: P, activity: P) { VM.store(vm as usize, SeqCst); ACT.store(activity as usize, SeqCst) }

unsafe fn slot(obj: P, i: usize) -> *const c_void { *(*(obj as *const *const *const c_void)).add(i) }
macro_rules! f { ($o:expr, $i:expr, $t:ty) => { std::mem::transmute::<*const c_void, $t>(slot($o, $i)) } }

struct Env(P);
impl Env {
    /// Exceção Java pendente vira `None` (e é limpa).
    unsafe fn ok(&self, r: P) -> Option<P> {
        if f!(self.0, 228, unsafe extern "C" fn(P) -> u8)(self.0) != 0 { f!(self.0, 17, unsafe extern "C" fn(P))(self.0); return None }
        (!r.is_null()).then_some(r)
    }
    unsafe fn class(&self, n: &str) -> Option<P> { let n = CString::new(n).ok()?; let r = f!(self.0, 6, unsafe extern "C" fn(P, *const c_char) -> P)(self.0, n.as_ptr()); self.ok(r) }
    unsafe fn class_of(&self, o: P) -> P { f!(self.0, 31, unsafe extern "C" fn(P, P) -> P)(self.0, o) }
    unsafe fn method(&self, c: P, n: &str, sig: &str, is_static: bool) -> Option<P> {
        let (n, s) = (CString::new(n).ok()?, CString::new(sig).ok()?);
        let r = f!(self.0, if is_static { 113 } else { 33 }, unsafe extern "C" fn(P, P, *const c_char, *const c_char) -> P)(self.0, c, n.as_ptr(), s.as_ptr());
        self.ok(r)
    }
    /// `i`: 30 = NewObjectA, 36 = CallObjectMethodA, 116 = CallStaticObjectMethodA.
    unsafe fn call(&self, i: usize, o: P, m: P, a: &[u64]) -> Option<P> { let r = f!(self.0, i, unsafe extern "C" fn(P, P, P, *const u64) -> P)(self.0, o, m, a.as_ptr()); self.ok(r) }
    unsafe fn void(&self, o: P, name: &str, sig: &str, a: &[u64]) -> Option<()> {
        let m = self.method(self.class_of(o), name, sig, false)?;
        f!(self.0, 63, unsafe extern "C" fn(P, P, P, *const u64))(self.0, o, m, a.as_ptr());
        if f!(self.0, 228, unsafe extern "C" fn(P) -> u8)(self.0) != 0 { f!(self.0, 17, unsafe extern "C" fn(P))(self.0); return None }
        Some(())
    }
    unsafe fn string(&self, s: &str) -> Option<u64> { let s = CString::new(s).ok()?; let r = f!(self.0, 167, unsafe extern "C" fn(P, *const c_char) -> P)(self.0, s.as_ptr()); self.ok(r).map(|p| p as u64) }
    unsafe fn read(&self, s: P) -> Option<String> {
        let c = f!(self.0, 169, unsafe extern "C" fn(P, P, *mut u8) -> *const c_char)(self.0, s, std::ptr::null_mut());
        if c.is_null() { return None }
        let out = CStr::from_ptr(c).to_string_lossy().into_owned();
        f!(self.0, 170, unsafe extern "C" fn(P, P, *const c_char))(self.0, s, c);
        Some(out)
    }
}

/// Anexa a thread à JVM, roda `g` e desanexa (que libera as referências locais).
fn with_env<T>(g: impl FnOnce(&Env, P) -> Option<T>) -> Option<T> {
    let (vm, act) = (VM.load(SeqCst) as P, ACT.load(SeqCst) as P);
    if vm.is_null() || act.is_null() { return None }
    unsafe {
        let mut env: P = std::ptr::null_mut();
        if f!(vm, 4, unsafe extern "C" fn(P, *mut P, P) -> i32)(vm, &mut env, std::ptr::null_mut()) != 0 { return None }
        let r = g(&Env(env), act);
        f!(vm, 5, unsafe extern "C" fn(P) -> i32)(vm);
        r
    }
}

/// Corpo da resposta de um GET (`new Scanner(stream).useDelimiter("\\A").next()`).
pub fn get(url: &str) -> Option<String> {
    with_env(|e, _| unsafe {
        let c = e.class("java/net/URL")?;
        let u = e.call(30, c, e.method(c, "<init>", "(Ljava/lang/String;)V", false)?, &[e.string(url)?])?;
        let con = e.call(36, u, e.method(c, "openConnection", "()Ljava/net/URLConnection;", false)?, &[])?;
        e.void(con, "setConnectTimeout", "(I)V", &[5000])?;
        e.void(con, "setReadTimeout", "(I)V", &[15000])?;
        let input = e.call(36, con, e.method(e.class_of(con), "getInputStream", "()Ljava/io/InputStream;", false)?, &[])?;
        let sc = e.class("java/util/Scanner")?;
        let s = e.call(30, sc, e.method(sc, "<init>", "(Ljava/io/InputStream;)V", false)?, &[input as u64])?;
        e.call(36, s, e.method(sc, "useDelimiter", "(Ljava/lang/String;)Ljava/util/Scanner;", false)?, &[e.string("\\A")?])?;
        e.read(e.call(36, s, e.method(sc, "next", "()Ljava/lang/String;", false)?, &[])?)
    })
}

/// Abre `url` no navegador (que baixa o APK e chama o instalador do Android).
pub fn open_url(url: &str) -> bool {
    with_env(|e, act| unsafe {
        let uri = e.class("android/net/Uri")?;
        let u = e.call(116, uri, e.method(uri, "parse", "(Ljava/lang/String;)Landroid/net/Uri;", true)?, &[e.string(url)?])?;
        let it = e.class("android/content/Intent")?;
        let init = e.method(it, "<init>", "(Ljava/lang/String;Landroid/net/Uri;)V", false)?;
        let i = e.call(30, it, init, &[e.string("android.intent.action.VIEW")?, u as u64])?;
        e.void(act, "startActivity", "(Landroid/content/Intent;)V", &[i as u64])
    }).is_some()
}
