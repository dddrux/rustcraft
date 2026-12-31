//! Saída de som no Windows pela winmm (`waveOut`), sem libs externas.
use std::ffi::c_void;
use std::time::Duration;

#[repr(C, packed)] struct Format { tag: u16, channels: u16, rate: u32, bytes: u32, align: u16, bits: u16, extra: u16 }
#[repr(C)] struct Header { data: *mut i16, len: u32, recorded: u32, user: usize, flags: u32, loops: u32, next: *mut c_void, reserved: usize }
#[link(name = "winmm")]
extern "system" {
    fn waveOutOpen(h: *mut *mut c_void, device: u32, f: *const Format, cb: usize, inst: usize, flags: u32) -> u32;
    fn waveOutPrepareHeader(h: *mut c_void, hdr: *mut Header, size: u32) -> u32;
    fn waveOutWrite(h: *mut c_void, hdr: *mut Header, size: u32) -> u32;
    fn waveOutUnprepareHeader(h: *mut c_void, hdr: *mut Header, size: u32) -> u32;
    fn waveOutReset(h: *mut c_void) -> u32;
    fn waveOutClose(h: *mut c_void) -> u32;
}
const SIZE: u32 = std::mem::size_of::<Header>() as u32;
pub fn paused() -> bool { false }
/// Anel de 4 blocos de 20 ms. Vive inteiro na thread de som.
pub struct Stream { h: *mut c_void, blocks: Vec<(Box<Header>, Vec<i16>)>, at: usize, pending: Vec<i16>, block: usize }
unsafe impl Send for Stream {}
impl Stream {
    pub fn open(rate: i32, channels: i32, _low: bool) -> Option<Stream> {
        let (ch, rate) = (channels as u16, rate as u32);
        let f = Format { tag: 1, channels: ch, rate, bytes: rate * ch as u32 * 2, align: ch * 2, bits: 16, extra: 0 };
        let mut h = std::ptr::null_mut();
        if unsafe { waveOutOpen(&mut h, u32::MAX, &f, 0, 0, 0) } != 0 { return None }
        let block = (rate / 50) as usize * ch as usize;
        let blocks = (0..4).map(|_| (Box::new(Header { data: std::ptr::null_mut(), len: 0, recorded: 0, user: 0, flags: 0, loops: 0, next: std::ptr::null_mut(), reserved: 0 }), vec![0i16; block])).collect();
        Some(Stream { h, blocks, at: 0, pending: vec![], block })
    }
    pub fn write(&mut self, pcm: &[i16]) {
        self.pending.extend_from_slice(pcm);
        while self.pending.len() >= self.block {
            let (hdr, data) = &mut self.blocks[self.at];
            if !hdr.data.is_null() {
                while unsafe { std::ptr::read_volatile(&hdr.flags) } & 1 == 0 { std::thread::sleep(Duration::from_millis(2)) }   // WHDR_DONE
                unsafe { waveOutUnprepareHeader(self.h, &mut **hdr, SIZE) };
            }
            data.copy_from_slice(&self.pending[..self.block]);
            self.pending.drain(..self.block);
            (hdr.data, hdr.len, hdr.flags) = (data.as_mut_ptr(), self.block as u32 * 2, 0);
            unsafe {
                if waveOutPrepareHeader(self.h, &mut **hdr, SIZE) != 0 || waveOutWrite(self.h, &mut **hdr, SIZE) != 0 {
                    hdr.data = std::ptr::null_mut();
                    std::thread::sleep(Duration::from_millis(20));
                }
            }
            self.at = (self.at + 1) % self.blocks.len();
        }
    }
}
impl Drop for Stream { fn drop(&mut self) { unsafe { waveOutReset(self.h); for (h, _) in &mut self.blocks { if !h.data.is_null() { waveOutUnprepareHeader(self.h, &mut **h, SIZE); } } waveOutClose(self.h); } } }
