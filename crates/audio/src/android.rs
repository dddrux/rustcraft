//! Áudio do Android sem libs externas: AAudio (Android 8+, via dlopen) toca PCM; o MediaCodec do sistema decodifica as músicas OGG.
use std::ffi::{c_char, c_void, CStr};
use std::sync::{atomic::{AtomicBool, Ordering}, Arc};
use std::time::Duration;

type P = *mut c_void;
pub(crate) static PAUSED: AtomicBool = AtomicBool::new(false);
pub(crate) fn paused() -> bool { PAUSED.load(Ordering::Relaxed) }

#[link(name = "dl")] extern "C" { fn dlopen(f: *const c_char, flag: i32) -> P; fn dlsym(h: P, s: *const c_char) -> P; }

#[derive(Clone, Copy)]
struct Api {
    builder: extern "C" fn(*mut P) -> i32,
    rate: extern "C" fn(P, i32), channels: extern "C" fn(P, i32), format: extern "C" fn(P, i32), perf: extern "C" fn(P, i32),
    open: extern "C" fn(P, *mut P) -> i32, delete: extern "C" fn(P) -> i32,
    start: extern "C" fn(P) -> i32, write: extern "C" fn(P, *const c_void, i32, i64) -> i32, close: extern "C" fn(P) -> i32,
}
fn api() -> Option<Api> { unsafe {
    let lib = dlopen(b"libaaudio.so\0".as_ptr() as *const c_char, 2);
    if lib.is_null() { return None }
    macro_rules! f { ($n:literal) => {{ let p = dlsym(lib, concat!($n, "\0").as_ptr() as *const c_char); if p.is_null() { return None } std::mem::transmute(p) }} }
    Some(Api { builder: f!("AAudio_createStreamBuilder"), rate: f!("AAudioStreamBuilder_setSampleRate"), channels: f!("AAudioStreamBuilder_setChannelCount"),
        format: f!("AAudioStreamBuilder_setFormat"), perf: f!("AAudioStreamBuilder_setPerformanceMode"), open: f!("AAudioStreamBuilder_openStream"),
        delete: f!("AAudioStreamBuilder_delete"), start: f!("AAudioStream_requestStart"), write: f!("AAudioStream_write"), close: f!("AAudioStream_close") })
} }

/// Saída PCM 16 bits. `write` bloqueia no ritmo do aparelho.
pub(crate) struct Stream { api: Api, s: P, rate: i32, channels: i32, low: bool }
impl Stream {
    pub fn open(rate: i32, channels: i32, low: bool) -> Option<Stream> {
        let api = api()?;
        let mut b = std::ptr::null_mut();
        if (api.builder)(&mut b) != 0 { return None }
        (api.rate)(b, rate); (api.channels)(b, channels); (api.format)(b, 1);   // 1 = PCM_I16
        if low { (api.perf)(b, 12) }   // 12 = LOW_LATENCY
        let mut s = std::ptr::null_mut();
        let r = (api.open)(b, &mut s); (api.delete)(b);
        if r != 0 { return None }
        (api.start)(s);
        Some(Stream { api, s, rate, channels, low })
    }
    /// Escreve tudo; se o aparelho mudou (fone conectado/desconectado), reabre.
    pub fn write(&mut self, pcm: &[i16]) {
        let ch = self.channels.max(1) as usize;
        let mut at = 0;
        while at + ch <= pcm.len() {
            let n = (self.api.write)(self.s, pcm[at..].as_ptr() as *const c_void, ((pcm.len() - at) / ch) as i32, 200_000_000);
            if n <= 0 {
                std::thread::sleep(Duration::from_millis(100));
                if let Some(new) = Stream::open(self.rate, self.channels, self.low) { *self = new }
                return;
            }
            at += n as usize * ch;
        }
    }
}
unsafe impl Send for Stream {}   // o handle AAudio é usado por um thread de cada vez
impl Drop for Stream { fn drop(&mut self) { (self.api.close)(self.s); } }

#[repr(C)] struct Info { offset: i32, size: i32, time: i64, flags: u32 }
#[link(name = "mediandk")] extern "C" {
    fn AMediaExtractor_new() -> P;
    fn AMediaExtractor_delete(e: P) -> i32;
    fn AMediaExtractor_setDataSourceFd(e: P, fd: i32, off: i64, len: i64) -> i32;
    fn AMediaExtractor_getTrackFormat(e: P, i: usize) -> P;
    fn AMediaExtractor_selectTrack(e: P, i: usize) -> i32;
    fn AMediaExtractor_readSampleData(e: P, buf: *mut u8, cap: usize) -> isize;
    fn AMediaExtractor_getSampleTime(e: P) -> i64;
    fn AMediaExtractor_advance(e: P) -> bool;
    fn AMediaFormat_getString(f: P, k: *const c_char, out: *mut *const c_char) -> bool;
    fn AMediaFormat_getInt32(f: P, k: *const c_char, out: *mut i32) -> bool;
    fn AMediaFormat_delete(f: P) -> i32;
    fn AMediaCodec_createDecoderByType(mime: *const c_char) -> P;
    fn AMediaCodec_configure(c: P, f: P, surface: P, crypto: P, flags: u32) -> i32;
    fn AMediaCodec_start(c: P) -> i32;
    fn AMediaCodec_stop(c: P) -> i32;
    fn AMediaCodec_delete(c: P) -> i32;
    fn AMediaCodec_dequeueInputBuffer(c: P, timeout_us: i64) -> isize;
    fn AMediaCodec_getInputBuffer(c: P, i: usize, cap: *mut usize) -> *mut u8;
    fn AMediaCodec_queueInputBuffer(c: P, i: usize, off: isize, size: usize, time: u64, flags: u32) -> i32;
    fn AMediaCodec_dequeueOutputBuffer(c: P, info: *mut Info, timeout_us: i64) -> isize;
    fn AMediaCodec_getOutputBuffer(c: P, i: usize, cap: *mut usize) -> *mut u8;
    fn AMediaCodec_getOutputFormat(c: P) -> P;
    fn AMediaCodec_releaseOutputBuffer(c: P, i: usize, render: bool) -> i32;
}
unsafe fn int(f: P, k: &[u8], default: i32) -> i32 { let mut v = 0; if AMediaFormat_getInt32(f, k.as_ptr() as *const c_char, &mut v) { v } else { default } }

/// Decodifica e toca `path` até o fim ou até `stop`.
unsafe fn decode(path: &std::path::Path, volume: f32, stop: &AtomicBool) {
    use std::os::fd::AsRawFd;
    let Ok(file) = std::fs::File::open(path) else { return };
    let len = file.metadata().map_or(0, |m| m.len() as i64);
    let ex = AMediaExtractor_new();
    if AMediaExtractor_setDataSourceFd(ex, file.as_raw_fd(), 0, len) != 0 { AMediaExtractor_delete(ex); return }
    let format = AMediaExtractor_getTrackFormat(ex, 0);
    let mut mime = std::ptr::null();
    let codec = if !format.is_null() && AMediaFormat_getString(format, b"mime\0".as_ptr() as *const c_char, &mut mime) {
        AMediaCodec_createDecoderByType(CStr::from_ptr(mime).as_ptr())
    } else { std::ptr::null_mut() };
    if !codec.is_null() && AMediaCodec_configure(codec, format, std::ptr::null_mut(), std::ptr::null_mut(), 0) == 0 && AMediaCodec_start(codec) == 0 {
        AMediaExtractor_selectTrack(ex, 0);
        let (mut rate, mut channels) = (int(format, b"sample-rate\0", 44100), int(format, b"channel-count\0", 2));
        let (mut out, mut eof, mut idle): (Option<Stream>, bool, u32) = (None, false, 0);
        while !stop.load(Ordering::Relaxed) && idle < 500 {
            if paused() { std::thread::sleep(Duration::from_millis(100)); continue }
            if !eof {
                let i = AMediaCodec_dequeueInputBuffer(codec, 0);
                if i >= 0 {
                    let mut cap = 0;
                    let buf = AMediaCodec_getInputBuffer(codec, i as usize, &mut cap);
                    let n = AMediaExtractor_readSampleData(ex, buf, cap);
                    eof = n < 0;
                    AMediaCodec_queueInputBuffer(codec, i as usize, 0, n.max(0) as usize, AMediaExtractor_getSampleTime(ex).max(0) as u64, if eof { 4 } else { 0 });
                    if !eof { AMediaExtractor_advance(ex); }
                }
            }
            let mut info = Info { offset: 0, size: 0, time: 0, flags: 0 };
            let o = AMediaCodec_dequeueOutputBuffer(codec, &mut info, 10_000);
            if o >= 0 {
                idle = 0;
                let mut cap = 0;
                let buf = AMediaCodec_getOutputBuffer(codec, o as usize, &mut cap);
                let bytes = std::slice::from_raw_parts(buf.add(info.offset as usize), info.size as usize);
                let pcm: Vec<i16> = bytes.chunks_exact(2).map(|b| (i16::from_le_bytes([b[0], b[1]]) as f32 * volume) as i16).collect();
                if out.is_none() { out = Stream::open(rate, channels, false) }
                let Some(s) = &mut out else { break };
                s.write(&pcm);
                AMediaCodec_releaseOutputBuffer(codec, o as usize, false);
                if info.flags & 4 != 0 { break }
            } else if o == -2 {   // formato de saída definido
                let f = AMediaCodec_getOutputFormat(codec);
                rate = int(f, b"sample-rate\0", rate); channels = int(f, b"channel-count\0", channels);
                AMediaFormat_delete(f);
            } else { idle += 1 }
        }
        AMediaCodec_stop(codec);
    }
    if !codec.is_null() { AMediaCodec_delete(codec); }
    if !format.is_null() { AMediaFormat_delete(format); }
    AMediaExtractor_delete(ex);
}

/// Faixa tocando num thread; mesma interface que `std::process::Child` usa no desktop.
pub struct Track { stop: Arc<AtomicBool>, thread: Option<std::thread::JoinHandle<()>> }
impl Track {
    pub fn play(path: std::path::PathBuf, volume: f32) -> Option<Track> {
        api()?;
        let stop = Arc::new(AtomicBool::new(false));
        let s = stop.clone();
        let thread = std::thread::spawn(move || unsafe { decode(&path, volume, &s) });
        Some(Track { stop, thread: Some(thread) })
    }
    pub fn try_wait(&mut self) -> std::io::Result<Option<()>> { Ok(self.thread.as_ref().map_or(true, |t| t.is_finished()).then_some(())) }
    pub fn kill(&mut self) -> std::io::Result<()> { self.stop.store(true, Ordering::Relaxed); Ok(()) }
    pub fn wait(&mut self) -> std::io::Result<()> { if let Some(t) = self.thread.take() { let _ = t.join(); } Ok(()) }
}
