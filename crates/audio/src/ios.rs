//! Áudio do iOS sem libs externas: AudioQueue (AudioToolbox) toca os efeitos em PCM 16 bits.
use std::ffi::c_void;
use std::sync::{atomic::{AtomicBool, Ordering}, Condvar, Mutex};
use std::time::Duration;

type P = *mut c_void;
pub(crate) static PAUSED: AtomicBool = AtomicBool::new(false);
pub(crate) fn paused() -> bool { PAUSED.load(Ordering::Relaxed) }

#[repr(C)] struct Format { rate: f64, id: u32, flags: u32, packet_bytes: u32, packet_frames: u32, frame_bytes: u32, channels: u32, bits: u32, reserved: u32 }
#[repr(C)] struct Buffer { capacity: u32, data: P, size: u32, user: P, desc_capacity: u32, desc: P, desc_count: u32 }

#[link(name = "AudioToolbox", kind = "framework")] extern "C" {
    fn AudioQueueNewOutput(f: *const Format, cb: extern "C" fn(P, P, *mut Buffer), user: P, run_loop: P, mode: P, flags: u32, q: *mut P) -> i32;
    fn AudioQueueAllocateBuffer(q: P, size: u32, out: *mut *mut Buffer) -> i32;
    fn AudioQueueEnqueueBuffer(q: P, b: *mut Buffer, n: u32, desc: P) -> i32;
    fn AudioQueueStart(q: P, time: P) -> i32;
    fn AudioQueueDispose(q: P, immediate: u8) -> i32;
}

const BUFFERS: usize = 4;
const BYTES: usize = 2048;
/// Buffers livres (endereços); o callback devolve, `write` consome.
struct Free { list: Mutex<Vec<usize>>, ready: Condvar }

extern "C" fn done(user: P, _: P, b: *mut Buffer) {
    let free = unsafe { &*(user as *const Free) };
    free.list.lock().unwrap_or_else(|e| e.into_inner()).push(b as usize);
    free.ready.notify_one();
}

pub(crate) struct Stream { q: P, free: Box<Free>, started: bool }
impl Stream {
    pub fn open(rate: i32, channels: i32, _low: bool) -> Option<Stream> {
        let ch = channels.max(1) as u32;
        // 'lpcm', inteiro com sinal + empacotado
        let f = Format { rate: rate as f64, id: u32::from_be_bytes(*b"lpcm"), flags: 4 | 8, packet_bytes: 2 * ch, packet_frames: 1, frame_bytes: 2 * ch, channels: ch, bits: 16, reserved: 0 };
        let free = Box::new(Free { list: Mutex::new(Vec::new()), ready: Condvar::new() });
        let mut q = std::ptr::null_mut();
        let user = &*free as *const Free as P;
        if unsafe { AudioQueueNewOutput(&f, done, user, std::ptr::null_mut(), std::ptr::null_mut(), 0, &mut q) } != 0 { return None }
        let s = Stream { q, free, started: false };
        for _ in 0..BUFFERS {
            let mut b = std::ptr::null_mut();
            if unsafe { AudioQueueAllocateBuffer(s.q, BYTES as u32, &mut b) } != 0 { return None }
            s.free.list.lock().unwrap_or_else(|e| e.into_inner()).push(b as usize);
        }
        Some(s)
    }
    /// Bloqueia no ritmo do aparelho.
    pub fn write(&mut self, pcm: &[i16]) {
        for part in pcm.chunks(BYTES / 2) {
            let b = {
                let list = self.free.list.lock().unwrap_or_else(|e| e.into_inner());
                let (mut list, _) = self.free.ready.wait_timeout_while(list, Duration::from_millis(200), |l| l.is_empty()).unwrap_or_else(|e| e.into_inner());
                list.pop()
            };
            // nada voltou: a fila parou (ligação, segundo plano); tenta religar
            let Some(b) = b else { unsafe { AudioQueueStart(self.q, std::ptr::null_mut()) }; return };
            let b = b as *mut Buffer;
            unsafe {
                std::ptr::copy_nonoverlapping(part.as_ptr() as *const u8, (*b).data as *mut u8, part.len() * 2);
                (*b).size = (part.len() * 2) as u32;
                if AudioQueueEnqueueBuffer(self.q, b, 0, std::ptr::null_mut()) != 0 {
                    self.free.list.lock().unwrap_or_else(|e| e.into_inner()).push(b as usize);
                    return;
                }
                if !self.started { self.started = AudioQueueStart(self.q, std::ptr::null_mut()) == 0; }
            }
        }
    }
}
unsafe impl Send for Stream {}   // usado só pelo thread de mixagem
impl Drop for Stream { fn drop(&mut self) { unsafe { AudioQueueDispose(self.q, 1); } } }
