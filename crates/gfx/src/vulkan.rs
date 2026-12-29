//! Backend Vulkan 1.0 (Linux/Windows; qualquer `Platform` que ofereça `vk_exts`/`vk_surface`). libvulkan por dlopen, FFI à mão, sem crates.
//! Estado: instância/dispositivo/swapchain/render pass (patch 22) + atlas, SPIR-V gerado (`spirv.rs`), 3 pipelines e desenho dos lotes (patch 23).
use super::*;
use std::ffi::{c_char, c_void, CString};

type H = usize;   // handle despachável (ponteiro)
type N = u64;     // handle não despachável

macro_rules! vk_fns { ($s:ident, $($f:ident = $n:literal ($($t:ty),*) $(-> $r:ty)?;)*) => {
    struct $s { $($f: unsafe extern "system" fn($($t),*) $(-> $r)?),* }
    impl $s { fn load(l: &dyn Fn(&str) -> *const c_void) -> Result<$s, String> { Ok($s { $($f: {
        let p = l($n); if p.is_null() { return Err(format!("Vulkan: {} ausente", $n)) }
        unsafe { std::mem::transmute::<*const c_void, unsafe extern "system" fn($($t),*) $(-> $r)?>(p) } }),* }) } }
} }
// ---- estruturas (layout C da especificação 1.0) ----
#[repr(C)] struct AppInfo { st: u32, next: *const c_void, name: *const c_char, ver: u32, engine: *const c_char, eng_ver: u32, api: u32 }
#[repr(C)] struct InstInfo { st: u32, next: *const c_void, flags: u32, app: *const AppInfo, nl: u32, layers: *const *const c_char, ne: u32, exts: *const *const c_char }
#[repr(C)] struct QInfo { st: u32, next: *const c_void, flags: u32, family: u32, count: u32, prio: *const f32 }
#[repr(C)] struct DevInfo { st: u32, next: *const c_void, flags: u32, nq: u32, q: *const QInfo, nl: u32, layers: *const *const c_char, ne: u32, exts: *const *const c_char, feat: *const c_void }
#[repr(C)] struct QFam { flags: u32, count: u32, tsvb: u32, gran: [u32; 3] }
#[repr(C)] struct MemProps { n: u32, types: [[u32; 2]; 32], nh: u32, heaps: [[u64; 2]; 16] }
#[repr(C)] struct MemReq { size: u64, align: u64, bits: u32 }
#[repr(C)] struct MemAlloc { st: u32, next: *const c_void, size: u64, ty: u32 }
#[repr(C)] struct SwapInfo { st: u32, next: *const c_void, flags: u32, surf: N, min: u32, fmt: u32, space: u32, ext: [u32; 2], layers: u32, usage: u32, share: u32, nqf: u32, qf: *const u32, pre: u32, alpha: u32, mode: u32, clipped: u32, old: N }
#[repr(C)] struct PresentInfo { st: u32, next: *const c_void, nw: u32, wait: *const N, ns: u32, sc: *const N, idx: *const u32, res: *mut i32 }
#[repr(C)] struct ViewInfo { st: u32, next: *const c_void, flags: u32, img: N, ty: u32, fmt: u32, comp: [u32; 4], range: [u32; 5] }
#[repr(C)] struct ImgInfo { st: u32, next: *const c_void, flags: u32, ty: u32, fmt: u32, ext: [u32; 3], mips: u32, layers: u32, samples: u32, tiling: u32, usage: u32, share: u32, nqf: u32, qf: *const u32, layout: u32 }
#[repr(C)] struct BufInfo { st: u32, next: *const c_void, flags: u32, size: u64, usage: u32, share: u32, nqf: u32, qf: *const u32 }
#[repr(C)] struct AttDesc { flags: u32, fmt: u32, samples: u32, load: u32, store: u32, sload: u32, sstore: u32, init: u32, fin: u32 }
#[repr(C)] struct AttRef { att: u32, layout: u32 }
#[repr(C)] struct SubDesc { flags: u32, bind: u32, nin: u32, inp: *const AttRef, nc: u32, col: *const AttRef, res: *const AttRef, depth: *const AttRef, np: u32, pres: *const u32 }
#[repr(C)] struct SubDep { src: u32, dst: u32, ss: u32, ds: u32, sa: u32, da: u32, flags: u32 }
#[repr(C)] struct RpInfo { st: u32, next: *const c_void, flags: u32, na: u32, att: *const AttDesc, ns: u32, sub: *const SubDesc, nd: u32, dep: *const SubDep }
#[repr(C)] struct FbInfo { st: u32, next: *const c_void, flags: u32, rp: N, na: u32, att: *const N, w: u32, h: u32, layers: u32 }
#[repr(C)] struct PoolInfo { st: u32, next: *const c_void, flags: u32, family: u32 }
#[repr(C)] struct CmdAlloc { st: u32, next: *const c_void, pool: N, level: u32, count: u32 }
#[repr(C)] struct CmdBegin { st: u32, next: *const c_void, flags: u32, inh: *const c_void }
#[repr(C)] struct RpBegin { st: u32, next: *const c_void, rp: N, fb: N, area: [u32; 4], nc: u32, clear: *const [f32; 4] }
#[repr(C)] struct SyncInfo { st: u32, next: *const c_void, flags: u32 }
#[repr(C)] struct Submit { st: u32, next: *const c_void, nw: u32, wait: *const N, stage: *const u32, nc: u32, cmd: *const H, ns: u32, sig: *const N }
#[repr(C)] struct ImgBarrier { st: u32, next: *const c_void, sa: u32, da: u32, old: u32, new: u32, sqf: u32, dqf: u32, img: N, range: [u32; 5] }
#[repr(C)] struct ShMod { st: u32, next: *const c_void, flags: u32, size: usize, code: *const u32 }
#[repr(C)] struct DslBind { binding: u32, ty: u32, count: u32, stage: u32, imm: *const N }
#[repr(C)] struct DslInfo { st: u32, next: *const c_void, flags: u32, n: u32, b: *const DslBind }
#[repr(C)] struct PoolSize { ty: u32, count: u32 }
#[repr(C)] struct DpInfo { st: u32, next: *const c_void, flags: u32, max: u32, n: u32, sizes: *const PoolSize }
#[repr(C)] struct DsAlloc { st: u32, next: *const c_void, pool: N, n: u32, layouts: *const N }
#[repr(C)] struct ImgDesc { sampler: N, view: N, layout: u32 }
#[repr(C)] struct WriteDs { st: u32, next: *const c_void, set: N, binding: u32, arr: u32, count: u32, ty: u32, img: *const ImgDesc, buf: *const c_void, tb: *const c_void }
#[repr(C)] struct PcRange { stage: u32, off: u32, size: u32 }
#[repr(C)] struct PlInfo { st: u32, next: *const c_void, flags: u32, nl: u32, layouts: *const N, npc: u32, pc: *const PcRange }
#[repr(C)] struct SamplerInfo { st: u32, next: *const c_void, flags: u32, mag: u32, min: u32, mip: u32, u: u32, v: u32, w: u32, bias: f32, an: u32, amax: f32, cmp: u32, cop: u32, lo: f32, hi: f32, border: u32, unnorm: u32 }
#[repr(C)] struct StageInfo { st: u32, next: *const c_void, flags: u32, stage: u32, module: N, name: *const c_char, spec: *const c_void }
#[repr(C)] struct VtxBind { binding: u32, stride: u32, rate: u32 }
#[repr(C)] struct VtxAttr { loc: u32, binding: u32, fmt: u32, off: u32 }
#[repr(C)] struct ViState { st: u32, next: *const c_void, flags: u32, nb: u32, b: *const VtxBind, na: u32, a: *const VtxAttr }
#[repr(C)] struct IaState { st: u32, next: *const c_void, flags: u32, topo: u32, restart: u32 }
#[repr(C)] struct VpState { st: u32, next: *const c_void, flags: u32, nv: u32, v: *const c_void, ns: u32, s: *const c_void }
#[repr(C)] struct RsState { st: u32, next: *const c_void, flags: u32, clamp: u32, discard: u32, poly: u32, cull: u32, front: u32, bias: u32, bf: f32, bc: f32, bs: f32, line: f32 }
#[repr(C)] struct MsState { st: u32, next: *const c_void, flags: u32, samples: u32, sshade: u32, min: f32, mask: *const u32, a2c: u32, a21: u32 }
#[repr(C)] struct DsState { st: u32, next: *const c_void, flags: u32, test: u32, write: u32, op: u32, bounds: u32, stencil: u32, front: [u32; 7], back: [u32; 7], minb: f32, maxb: f32 }
#[repr(C)] struct CbAtt { en: u32, sc: u32, dc: u32, op: u32, sa: u32, da: u32, aop: u32, mask: u32 }
#[repr(C)] struct CbState { st: u32, next: *const c_void, flags: u32, logic: u32, lop: u32, n: u32, att: *const CbAtt, bc: [f32; 4] }
#[repr(C)] struct DynState { st: u32, next: *const c_void, flags: u32, n: u32, d: *const u32 }
#[repr(C)] struct GpInfo { st: u32, next: *const c_void, flags: u32, ns: u32, stages: *const StageInfo, vi: *const ViState, ia: *const IaState, tess: *const c_void, vp: *const VpState, rs: *const RsState, ms: *const MsState, ds: *const DsState, cb: *const CbState, dy: *const DynState, layout: N, rp: N, sub: u32, base: N, bidx: i32 }
#[repr(C)] struct BufImgCopy { off: u64, row: u32, hgt: u32, sub: [u32; 4], io: [i32; 3], ie: [u32; 3] }

vk_fns! { I,
    destroy_instance = "vkDestroyInstance"(H, *const c_void); enum_pd = "vkEnumeratePhysicalDevices"(H, *mut u32, *mut H) -> i32;
    pd_props = "vkGetPhysicalDeviceProperties"(H, *mut u8); pd_queues = "vkGetPhysicalDeviceQueueFamilyProperties"(H, *mut u32, *mut QFam);
    pd_mem = "vkGetPhysicalDeviceMemoryProperties"(H, *mut MemProps); pd_fmt = "vkGetPhysicalDeviceFormatProperties"(H, u32, *mut [u32; 3]);
    create_device = "vkCreateDevice"(H, *const DevInfo, *const c_void, *mut H) -> i32; gdpa = "vkGetDeviceProcAddr"(H, *const c_char) -> *const c_void;
    destroy_surface = "vkDestroySurfaceKHR"(H, N, *const c_void); surf_support = "vkGetPhysicalDeviceSurfaceSupportKHR"(H, u32, N, *mut u32) -> i32;
    surf_caps = "vkGetPhysicalDeviceSurfaceCapabilitiesKHR"(H, N, *mut [u32; 13]) -> i32;
    surf_fmts = "vkGetPhysicalDeviceSurfaceFormatsKHR"(H, N, *mut u32, *mut [u32; 2]) -> i32; surf_modes = "vkGetPhysicalDeviceSurfacePresentModesKHR"(H, N, *mut u32, *mut u32) -> i32;
}
vk_fns! { D,
    get_queue = "vkGetDeviceQueue"(H, u32, u32, *mut H); destroy_device = "vkDestroyDevice"(H, *const c_void); wait_idle = "vkDeviceWaitIdle"(H) -> i32;
    create_swap = "vkCreateSwapchainKHR"(H, *const SwapInfo, *const c_void, *mut N) -> i32; destroy_swap = "vkDestroySwapchainKHR"(H, N, *const c_void);
    get_images = "vkGetSwapchainImagesKHR"(H, N, *mut u32, *mut N) -> i32; acquire = "vkAcquireNextImageKHR"(H, N, u64, N, N, *mut u32) -> i32; present = "vkQueuePresentKHR"(H, *const PresentInfo) -> i32;
    create_view = "vkCreateImageView"(H, *const ViewInfo, *const c_void, *mut N) -> i32; destroy_view = "vkDestroyImageView"(H, N, *const c_void);
    create_image = "vkCreateImage"(H, *const ImgInfo, *const c_void, *mut N) -> i32; destroy_image = "vkDestroyImage"(H, N, *const c_void);
    img_reqs = "vkGetImageMemoryRequirements"(H, N, *mut MemReq); bind_image = "vkBindImageMemory"(H, N, N, u64) -> i32;
    create_buffer = "vkCreateBuffer"(H, *const BufInfo, *const c_void, *mut N) -> i32; destroy_buffer = "vkDestroyBuffer"(H, N, *const c_void);
    buf_reqs = "vkGetBufferMemoryRequirements"(H, N, *mut MemReq); bind_buffer = "vkBindBufferMemory"(H, N, N, u64) -> i32;
    alloc = "vkAllocateMemory"(H, *const MemAlloc, *const c_void, *mut N) -> i32; free_mem = "vkFreeMemory"(H, N, *const c_void); map = "vkMapMemory"(H, N, u64, u64, u32, *mut *mut u8) -> i32;
    create_rp = "vkCreateRenderPass"(H, *const RpInfo, *const c_void, *mut N) -> i32; destroy_rp = "vkDestroyRenderPass"(H, N, *const c_void);
    create_fb = "vkCreateFramebuffer"(H, *const FbInfo, *const c_void, *mut N) -> i32; destroy_fb = "vkDestroyFramebuffer"(H, N, *const c_void);
    create_pool = "vkCreateCommandPool"(H, *const PoolInfo, *const c_void, *mut N) -> i32; destroy_pool = "vkDestroyCommandPool"(H, N, *const c_void);
    alloc_cmds = "vkAllocateCommandBuffers"(H, *const CmdAlloc, *mut H) -> i32; begin_cmd = "vkBeginCommandBuffer"(H, *const CmdBegin) -> i32; end_cmd = "vkEndCommandBuffer"(H) -> i32; reset_cmd = "vkResetCommandBuffer"(H, u32) -> i32;
    cmd_begin_rp = "vkCmdBeginRenderPass"(H, *const RpBegin, u32); cmd_end_rp = "vkCmdEndRenderPass"(H);
    cmd_barrier = "vkCmdPipelineBarrier"(H, u32, u32, u32, u32, *const c_void, u32, *const c_void, u32, *const ImgBarrier);
    cmd_img2buf = "vkCmdCopyImageToBuffer"(H, N, u32, N, u32, *const BufImgCopy);
    create_fence = "vkCreateFence"(H, *const SyncInfo, *const c_void, *mut N) -> i32; destroy_fence = "vkDestroyFence"(H, N, *const c_void);
    wait_fences = "vkWaitForFences"(H, u32, *const N, u32, u64) -> i32; reset_fences = "vkResetFences"(H, u32, *const N) -> i32;
    create_sem = "vkCreateSemaphore"(H, *const SyncInfo, *const c_void, *mut N) -> i32; destroy_sem = "vkDestroySemaphore"(H, N, *const c_void);
    submit = "vkQueueSubmit"(H, u32, *const Submit, N) -> i32; queue_wait = "vkQueueWaitIdle"(H) -> i32;
    create_shader = "vkCreateShaderModule"(H, *const ShMod, *const c_void, *mut N) -> i32; destroy_shader = "vkDestroyShaderModule"(H, N, *const c_void);
    create_dsl = "vkCreateDescriptorSetLayout"(H, *const DslInfo, *const c_void, *mut N) -> i32; destroy_dsl = "vkDestroyDescriptorSetLayout"(H, N, *const c_void);
    create_dpool = "vkCreateDescriptorPool"(H, *const DpInfo, *const c_void, *mut N) -> i32; destroy_dpool = "vkDestroyDescriptorPool"(H, N, *const c_void);
    alloc_sets = "vkAllocateDescriptorSets"(H, *const DsAlloc, *mut N) -> i32; update_sets = "vkUpdateDescriptorSets"(H, u32, *const WriteDs, u32, *const c_void);
    create_layout = "vkCreatePipelineLayout"(H, *const PlInfo, *const c_void, *mut N) -> i32; destroy_layout = "vkDestroyPipelineLayout"(H, N, *const c_void);
    create_pipes = "vkCreateGraphicsPipelines"(H, N, u32, *const GpInfo, *const c_void, *mut N) -> i32; destroy_pipe = "vkDestroyPipeline"(H, N, *const c_void);
    create_sampler = "vkCreateSampler"(H, *const SamplerInfo, *const c_void, *mut N) -> i32; destroy_sampler = "vkDestroySampler"(H, N, *const c_void);
    cmd_bind_pipe = "vkCmdBindPipeline"(H, u32, N); cmd_bind_vb = "vkCmdBindVertexBuffers"(H, u32, u32, *const N, *const u64); cmd_bind_ib = "vkCmdBindIndexBuffer"(H, N, u64, u32);
    cmd_push = "vkCmdPushConstants"(H, N, u32, u32, u32, *const c_void); cmd_draw = "vkCmdDrawIndexed"(H, u32, u32, u32, i32, u32);
    cmd_viewport = "vkCmdSetViewport"(H, u32, u32, *const [f32; 6]); cmd_scissor = "vkCmdSetScissor"(H, u32, u32, *const [u32; 4]);
    cmd_bind_ds = "vkCmdBindDescriptorSets"(H, u32, N, u32, u32, *const N, u32, *const u32); cmd_buf2img = "vkCmdCopyBufferToImage"(H, N, N, u32, u32, *const BufImgCopy);
}

/// Mesma conversão do GL (linhas -> ordem de coluna); duplicada p/ o Vulkan não depender da feature `gl`.
fn colmajor(m: &[[f32; 4]; 4]) -> [f32; 16] { std::array::from_fn(|i| m[i % 4][i / 4]) }
struct Arena { buf: N, mem: N, ptr: *mut u8, cap: usize }
/// Bloco grande de malhas estáticas (host-visible; poucas alocações p/ respeitar maxMemoryAllocationCount). `free` = faixas livres (off, len), ordenadas e fundidas.
struct Block { buf: N, mem: N, ptr: *mut u8, free: Vec<(usize, usize)> }
/// Malha de chunk residente: bloco, offset dos vértices, bytes de vértices, nº de índices (índices logo após os vértices).
#[derive(Clone, Copy)] struct Mesh { blk: usize, off: usize, vlen: usize, n: usize }
const BLOCK: usize = 32 << 20;

const FRAMES: usize = 2;
const SKY: [f32; 4] = [0x78 as f32 / 255.0, 0xA7 as f32 / 255.0, 1.0, 1.0];   // mesmo céu do soft/GL
const OUT_OF_DATE: i32 = -1000001004;

fn chk(r: i32, what: &str) -> Result<(), String> { if r >= 0 { Ok(()) } else { Err(format!("Vulkan: {what} falhou ({r})")) } }
fn cs(s: &str) -> CString { CString::new(s).unwrap() }

struct Frame { cmd: H, fence: N, avail: N }

pub struct Vk {
    lib: usize, i: I, d: D, inst: H, pd: H, dev: H, q: H, surf: N, mp: MemProps, fmt: u32, dfmt: u32, mode: u32,
    ext: (u32, u32), want: (u32, u32), dirty: bool, sc: N, imgs: Vec<N>, views: Vec<N>, fbs: Vec<N>, done: Vec<N>, rp: N, depth: [N; 3],
    pool: N, fr: Vec<Frame>, arena: Vec<Arena>, dsl: N, dpool: N, set: N, lay: N, pipes: [N; 3], sampler: N, tex: [N; 3], cur: usize, capture: bool, cap: (N, N, *mut u8), pub info: String,
    blocks: Vec<Block>, meshes: std::collections::HashMap<u64, Mesh>, dead: Vec<(u64, Mesh)>, frame: u64,
}

impl Vk {
    /// `surface(instance, vkGetInstanceProcAddr)` cria o VkSurfaceKHR da janela (`Platform::vk_surface`). Erro = o chamador cai em GL/Soft.
    pub fn new(w: u32, h: u32, exts: &[&str], surface: &mut dyn FnMut(usize, *const c_void) -> u64) -> Result<Vk, String> { unsafe {
        let lib = crate::dl::open(&["libvulkan.so.1", "libvulkan.so", "vulkan-1.dll"]).ok_or("Vulkan: biblioteca não encontrada")?;
        let gipa_p = crate::dl::sym(lib, "vkGetInstanceProcAddr"); if gipa_p.is_null() { return Err("Vulkan: vkGetInstanceProcAddr ausente".into()) }
        let gipa: unsafe extern "system" fn(H, *const c_char) -> *const c_void = std::mem::transmute(gipa_p);
        let g = |inst: H, n: &str| gipa(inst, cs(n).as_ptr());
        let create: unsafe extern "system" fn(*const InstInfo, *const c_void, *mut H) -> i32 = std::mem::transmute(g(0, "vkCreateInstance"));
        let (en, ev): (Vec<CString>, Vec<CString>) = (exts.iter().map(|e| cs(e)).collect(), vec![cs("VK_LAYER_KHRONOS_validation")]);
        let (ep, lp): (Vec<*const c_char>, Vec<*const c_char>) = (en.iter().map(|c| c.as_ptr()).collect(), ev.iter().map(|c| c.as_ptr()).collect());
        let val = std::env::var_os("RC_VK_VALIDATE").is_some();   // RC_VK_VALIDATE=1: camada de validação (precisa do SDK/pacote)
        let (app, name) = (cs("Rustcraft"), cs("rc-gfx"));
        let ai = AppInfo { st: 0, next: std::ptr::null(), name: app.as_ptr(), ver: 1, engine: name.as_ptr(), eng_ver: 1, api: 1 << 22 };
        let ii = InstInfo { st: 1, next: std::ptr::null(), flags: 0, app: &ai, nl: val as u32, layers: lp.as_ptr(), ne: ep.len() as u32, exts: ep.as_ptr() };
        let mut inst = 0; chk(create(&ii, std::ptr::null(), &mut inst), "vkCreateInstance")?;
        let i = I::load(&|n| g(inst, n))?;
        let surf = surface(inst, gipa_p); if surf == 0 { (i.destroy_instance)(inst, std::ptr::null()); return Err("Vulkan: sem superfície para a janela".into()) }

        // dispositivo físico: prefere GPU discreta; precisa de fila gráfica com suporte a apresentação
        let mut n = 0; (i.enum_pd)(inst, &mut n, std::ptr::null_mut()); if n == 0 { return Err("Vulkan: nenhuma GPU".into()) }
        let mut pds = vec![0; n as usize]; (i.enum_pd)(inst, &mut n, pds.as_mut_ptr());
        let mut best: Option<(i32, H, u32, String)> = None;
        for &pd in &pds {
            let (mut nq, mut props) = (0, vec![0u8; 1024]); (i.pd_queues)(pd, &mut nq, std::ptr::null_mut());
            let mut qs: Vec<QFam> = (0..nq).map(|_| QFam { flags: 0, count: 0, tsvb: 0, gran: [0; 3] }).collect(); (i.pd_queues)(pd, &mut nq, qs.as_mut_ptr());
            let Some(f) = (0..nq).find(|&f| { let mut ok = 0; qs[f as usize].flags & 1 != 0 && (i.surf_support)(pd, f, surf, &mut ok) >= 0 && ok != 0 }) else { continue };
            (i.pd_props)(pd, props.as_mut_ptr());
            let ty = u32::from_le_bytes(props[16..20].try_into().unwrap());
            let nm = String::from_utf8_lossy(&props[20..276]).trim_end_matches('\0').to_string();
            let score = match ty { 2 => 3, 1 => 2, 4 => 1, _ => 0 };
            if best.as_ref().map_or(true, |b| score > b.0) { best = Some((score, pd, f, nm)) }
        }
        let (_, pd, qf, info) = best.ok_or("Vulkan: nenhuma GPU com fila gráfica+apresentação")?;
        let prio = 1.0f32; let qi = QInfo { st: 2, next: std::ptr::null(), flags: 0, family: qf, count: 1, prio: &prio };
        let sw = cs("VK_KHR_swapchain"); let swp = sw.as_ptr();
        let di = DevInfo { st: 3, next: std::ptr::null(), flags: 0, nq: 1, q: &qi, nl: 0, layers: std::ptr::null(), ne: 1, exts: &swp, feat: std::ptr::null() };
        let mut dev = 0; chk((i.create_device)(pd, &di, std::ptr::null(), &mut dev), "vkCreateDevice")?;
        let d = D::load(&|n| (i.gdpa)(dev, cs(n).as_ptr()))?;
        let mut q = 0; (d.get_queue)(dev, qf, 0, &mut q);
        let mut mp: MemProps = std::mem::zeroed(); (i.pd_mem)(pd, &mut mp);
        // formatos: BGRA8 UNORM (igual ao soft/GL, sem sRGB) e profundidade
        let (mut nf, mut fm) = (0, vec![[0u32; 2]; 64]); (i.surf_fmts)(pd, surf, &mut nf, std::ptr::null_mut()); nf = nf.min(64); (i.surf_fmts)(pd, surf, &mut nf, fm.as_mut_ptr());
        let fmt = fm[..nf as usize].iter().map(|f| f[0]).find(|&f| f == 44).or(fm.first().map(|f| f[0])).unwrap_or(44);
        let dfmt = [126u32, 129, 130].into_iter().find(|&f| { let mut p = [0u32; 3]; (i.pd_fmt)(pd, f, &mut p); p[1] & 0x200 != 0 }).ok_or("Vulkan: sem formato de profundidade")?;
        let (mut nm, mut modes) = (0, vec![0u32; 16]); (i.surf_modes)(pd, surf, &mut nm, std::ptr::null_mut()); nm = nm.min(16); (i.surf_modes)(pd, surf, &mut nm, modes.as_mut_ptr());
        let has = |m: u32| modes[..nm as usize].contains(&m);
        // RC_VSYNC=1 -> FIFO; senão (FPS livre, como o GL) IMMEDIATE > MAILBOX > FIFO
        let vs = rc_core::settings::get().vsync;
        let mode = if vs { 2 } else if has(0) { 0 } else if has(1) { 1 } else { 2 };
        let mut v = Vk { lib, i, d, inst, pd, dev, q, surf, mp, fmt, dfmt, mode, ext: (0, 0), want: (w, h), dirty: false, sc: 0, imgs: vec![], views: vec![], fbs: vec![], done: vec![],
            rp: 0, depth: [0; 3], pool: 0, fr: vec![], arena: vec![], dsl: 0, dpool: 0, set: 0, lay: 0, pipes: [0; 3], sampler: 0, tex: [0; 3], cur: 0, capture: false, cap: (0, 0, std::ptr::null_mut()), info: format!("{info} | Vulkan"), blocks: vec![], meshes: Default::default(), dead: vec![], frame: 0 };
        v.make_pass()?; v.make_swap()?;
        let pi = PoolInfo { st: 39, next: std::ptr::null(), flags: 2, family: qf }; chk((v.d.create_pool)(dev, &pi, std::ptr::null(), &mut v.pool), "pool")?;
        for _ in 0..FRAMES {
            let (mut cmd, mut fence, mut avail) = (0, 0, 0);
            let ca = CmdAlloc { st: 40, next: std::ptr::null(), pool: v.pool, level: 0, count: 1 }; chk((v.d.alloc_cmds)(dev, &ca, &mut cmd), "cmd")?;
            let (fi, si) = (SyncInfo { st: 8, next: std::ptr::null(), flags: 1 }, SyncInfo { st: 9, next: std::ptr::null(), flags: 0 });
            chk((v.d.create_fence)(dev, &fi, std::ptr::null(), &mut fence), "fence")?; chk((v.d.create_sem)(dev, &si, std::ptr::null(), &mut avail), "semaphore")?;
            v.fr.push(Frame { cmd, fence, avail });
        }
        v.make_gpu()?;
        Ok(v)
    } }

    fn mem_type(&self, bits: u32, want: u32) -> Option<u32> { (0..self.mp.n).find(|&t| bits & (1 << t) != 0 && self.mp.types[t as usize][0] & want == want) }
    unsafe fn gpu_alloc(&self, r: &MemReq, props: u32) -> Result<N, String> {
        let ty = self.mem_type(r.bits, props).ok_or("Vulkan: tipo de memória indisponível")?;
        let mut m = 0; chk((self.d.alloc)(self.dev, &MemAlloc { st: 5, next: std::ptr::null(), size: r.size, ty }, std::ptr::null(), &mut m), "vkAllocateMemory")?; Ok(m)
    }

    /// Reserva `len` bytes (múltiplo de 4) num bloco; cria bloco novo se preciso.
    unsafe fn balloc(&mut self, len: usize) -> Option<(usize, usize)> {
        for (bi, b) in self.blocks.iter_mut().enumerate() {
            if let Some(k) = b.free.iter().position(|f| f.1 >= len) { let o = b.free[k].0; if b.free[k].1 == len { b.free.remove(k); } else { b.free[k] = (o + len, b.free[k].1 - len) } return Some((bi, o)) }
        }
        let cap = BLOCK.max(len);
        let (buf, mem, ptr) = self.mkbuf(cap as u64, 0x80 | 0x40, 2 | 4).ok()?;
        self.blocks.push(Block { buf, mem, ptr, free: if cap > len { vec![(len, cap - len)] } else { vec![] } });
        Some((self.blocks.len() - 1, 0))
    }
    fn bfree(&mut self, m: Mesh) {
        let len = m.vlen + m.n * 4; let f = &mut self.blocks[m.blk].free;
        let k = f.partition_point(|x| x.0 < m.off); f.insert(k, (m.off, len));
        if k + 1 < f.len() && f[k].0 + f[k].1 == f[k + 1].0 { f[k].1 += f[k + 1].1; f.remove(k + 1); }
        if k > 0 && f[k - 1].0 + f[k - 1].1 == f[k].0 { f[k - 1].1 += f[k].1; f.remove(k); }
    }
    unsafe fn mkbuf(&self, size: u64, usage: u32, props: u32) -> Result<(N, N, *mut u8), String> {
        let (d, dev) = (&self.d, self.dev); let (mut b, mut r) = (0, std::mem::zeroed::<MemReq>());
        chk((d.create_buffer)(dev, &BufInfo { st: 12, next: std::ptr::null(), flags: 0, size, usage, share: 0, nqf: 0, qf: std::ptr::null() }, std::ptr::null(), &mut b), "vkCreateBuffer")?;
        (d.buf_reqs)(dev, b, &mut r); let m = self.gpu_alloc(&r, props)?; chk((d.bind_buffer)(dev, b, m, 0), "vkBindBufferMemory")?;
        let mut p = std::ptr::null_mut(); if props & 2 != 0 { chk((d.map)(dev, m, 0, u64::MAX, 0, &mut p), "vkMapMemory")? } Ok((b, m, p))
    }

    /// Atlas (textura + sampler nearest), descriptor, shaders SPIR-V (gerados em Rust) e os 3 pipelines: 0 = sólido (z-test+z-write+cull), 1 = translúcido, 2 = UI.
    unsafe fn make_gpu(&mut self) -> Result<(), String> {
        let (d, dev, n0) = (&*(&self.d as *const D), self.dev, std::ptr::null::<c_void>());
        let (aw, ah, img) = crate::atlas::grid_mips();
        // textura: staging -> imagem RGBA8 (UNDEFINED -> TRANSFER_DST -> SHADER_READ_ONLY)
        let (sb, sm, sp) = self.mkbuf(img.len() as u64, 0x1, 2 | 4)?; std::ptr::copy_nonoverlapping(img.as_ptr(), sp, img.len());
        let ii = ImgInfo { st: 14, next: n0, flags: 0, ty: 1, fmt: 37, ext: [aw as u32, ah as u32, 1], mips: 1, layers: 1, samples: 1, tiling: 0, usage: 0x2 | 0x4, share: 0, nqf: 0, qf: std::ptr::null(), layout: 0 };
        chk((d.create_image)(dev, &ii, n0, &mut self.tex[0]), "atlas image")?;
        let mut r: MemReq = std::mem::zeroed(); (d.img_reqs)(dev, self.tex[0], &mut r); self.tex[1] = self.gpu_alloc(&r, 1)?; chk((d.bind_image)(dev, self.tex[0], self.tex[1], 0), "bind atlas")?;
        let vi = ViewInfo { st: 15, next: n0, flags: 0, img: self.tex[0], ty: 1, fmt: 37, comp: [0; 4], range: [1, 0, 1, 0, 1] };
        chk((d.create_view)(dev, &vi, n0, &mut self.tex[2]), "atlas view")?;
        let cmd = self.fr[0].cmd; let bar = |sa, da, old, new| ImgBarrier { st: 45, next: n0, sa, da, old, new, sqf: !0, dqf: !0, img: self.tex[0], range: [1, 0, 1, 0, 1] };
        (d.begin_cmd)(cmd, &CmdBegin { st: 42, next: n0, flags: 1, inh: n0 });
        (d.cmd_barrier)(cmd, 1, 0x1000, 0, 0, n0, 0, n0, 1, &bar(0, 0x1000, 0, 7));
        (d.cmd_buf2img)(cmd, sb, self.tex[0], 7, 1, &BufImgCopy { off: 0, row: 0, hgt: 0, sub: [1, 0, 0, 1], io: [0; 3], ie: [aw as u32, ah as u32, 1] });
        (d.cmd_barrier)(cmd, 0x1000, 0x80, 0, 0, n0, 0, n0, 1, &bar(0x1000, 0x20, 7, 5));
        (d.end_cmd)(cmd);
        let si = Submit { st: 4, next: n0, nw: 0, wait: std::ptr::null(), stage: std::ptr::null(), nc: 1, cmd: &cmd, ns: 0, sig: std::ptr::null() };
        chk((d.submit)(self.q, 1, &si, 0), "upload do atlas")?; (d.queue_wait)(self.q);
        (d.destroy_buffer)(dev, sb, n0); (d.free_mem)(dev, sm, n0);
        let sci = SamplerInfo { st: 31, next: n0, flags: 0, mag: 0, min: 0, mip: 0, u: 2, v: 2, w: 2, bias: 0.0, an: 0, amax: 1.0, cmp: 0, cop: 0, lo: 0.0, hi: 0.0, border: 0, unnorm: 0 };
        chk((d.create_sampler)(dev, &sci, n0, &mut self.sampler), "sampler")?;
        // descriptor + layout (push constants 112 B nos 2 estágios)
        let bind = DslBind { binding: 0, ty: 1, count: 1, stage: 0x10, imm: std::ptr::null() };
        chk((d.create_dsl)(dev, &DslInfo { st: 32, next: n0, flags: 0, n: 1, b: &bind }, n0, &mut self.dsl), "descriptor layout")?;
        let ps = PoolSize { ty: 1, count: 1 };
        chk((d.create_dpool)(dev, &DpInfo { st: 33, next: n0, flags: 0, max: 1, n: 1, sizes: &ps }, n0, &mut self.dpool), "descriptor pool")?;
        chk((d.alloc_sets)(dev, &DsAlloc { st: 34, next: n0, pool: self.dpool, n: 1, layouts: &self.dsl }, &mut self.set), "descriptor set")?;
        let desc = ImgDesc { sampler: self.sampler, view: self.tex[2], layout: 5 };
        (d.update_sets)(dev, 1, &WriteDs { st: 35, next: n0, set: self.set, binding: 0, arr: 0, count: 1, ty: 1, img: &desc, buf: n0, tb: n0 }, 0, n0);
        let pcr = PcRange { stage: 0x11, off: 0, size: 112 };
        chk((d.create_layout)(dev, &PlInfo { st: 30, next: n0, flags: 0, nl: 1, layouts: &self.dsl, npc: 1, pc: &pcr }, n0, &mut self.lay), "pipeline layout")?;
        // shaders + pipelines
        let (vs, fs) = (crate::spirv::vertex(), crate::spirv::fragment((aw as u32, ah as u32)));
        let sm = |c: &Vec<u32>| -> Result<N, String> { let mut m = 0; chk((d.create_shader)(dev, &ShMod { st: 16, next: n0, flags: 0, size: c.len() * 4, code: c.as_ptr() }, n0, &mut m), "shader")?; Ok(m) };
        let (vm, fm, name) = (sm(&vs)?, sm(&fs)?, cs("main"));
        let stages = [StageInfo { st: 18, next: n0, flags: 0, stage: 1, module: vm, name: name.as_ptr(), spec: n0 }, StageInfo { st: 18, next: n0, flags: 0, stage: 0x10, module: fm, name: name.as_ptr(), spec: n0 }];
        let binds = [VtxBind { binding: 0, stride: 24, rate: 0 }];   // Vertex: pos f32×3 @0 · uv u16×2 @12 · rgba u8×4 @16 · tile u16 @20
        let attrs = [VtxAttr { loc: 0, binding: 0, fmt: 106, off: 0 }, VtxAttr { loc: 1, binding: 0, fmt: 81, off: 12 }, VtxAttr { loc: 2, binding: 0, fmt: 37, off: 16 }, VtxAttr { loc: 3, binding: 0, fmt: 74, off: 20 }];
        let vin = ViState { st: 19, next: n0, flags: 0, nb: 1, b: binds.as_ptr(), na: 4, a: attrs.as_ptr() };
        let ia = IaState { st: 20, next: n0, flags: 0, topo: 3, restart: 0 };
        let vp = VpState { st: 22, next: n0, flags: 0, nv: 1, v: n0, ns: 1, s: n0 };   // viewport/scissor dinâmicos
        let dy = [0u32, 1]; let dys = DynState { st: 27, next: n0, flags: 0, n: 2, d: dy.as_ptr() };
        let ms = MsState { st: 24, next: n0, flags: 0, samples: 1, sshade: 0, min: 0.0, mask: std::ptr::null(), a2c: 0, a21: 0 };
        for k in 0..3 {
            // cull de trás só no sólido; frente = CCW (o y invertido no shader e o y p/ baixo do framebuffer se cancelam; confirmado por vkcmp)
            let rs = RsState { st: 23, next: n0, flags: 0, clamp: 0, discard: 0, poly: 0, cull: if k == 0 { 2 } else { 0 }, front: 0, bias: 0, bf: 0.0, bc: 0.0, bs: 0.0, line: 1.0 };
            let ds = DsState { st: 25, next: n0, flags: 0, test: (k < 2) as u32, write: (k == 0) as u32, op: 1, bounds: 0, stencil: 0, front: [0; 7], back: [0; 7], minb: 0.0, maxb: 1.0 };
            let at = CbAtt { en: (k > 0) as u32, sc: 6, dc: 7, op: 0, sa: 1, da: 0, aop: 0, mask: 0xF };
            let cb = CbState { st: 26, next: n0, flags: 0, logic: 0, lop: 0, n: 1, att: &at, bc: [0.0; 4] };
            let gp = GpInfo { st: 28, next: n0, flags: 0, ns: 2, stages: stages.as_ptr(), vi: &vin, ia: &ia, tess: n0, vp: &vp, rs: &rs, ms: &ms, ds: &ds, cb: &cb, dy: &dys, layout: self.lay, rp: self.rp, sub: 0, base: 0, bidx: -1 };
            chk((d.create_pipes)(dev, 0, 1, &gp, n0, &mut self.pipes[k]), "vkCreateGraphicsPipelines")?;
        }
        (d.destroy_shader)(dev, vm, n0); (d.destroy_shader)(dev, fm, n0);
        for _ in 0..FRAMES { let (buf, mem, ptr) = self.mkbuf(8 << 20, 0x80 | 0x40, 2 | 4)?; self.arena.push(Arena { buf, mem, ptr, cap: 8 << 20 }) }
        Ok(())
    }

    /// Render pass único: cor (limpa → PRESENT) + profundidade (limpa, descartada).
    unsafe fn make_pass(&mut self) -> Result<(), String> {
        let at = [AttDesc { flags: 0, fmt: self.fmt, samples: 1, load: 1, store: 0, sload: 2, sstore: 1, init: 0, fin: 1000001002 },
                  AttDesc { flags: 0, fmt: self.dfmt, samples: 1, load: 1, store: 1, sload: 2, sstore: 1, init: 0, fin: 3 }];
        let (c, dp) = (AttRef { att: 0, layout: 2 }, AttRef { att: 1, layout: 3 });
        let sub = SubDesc { flags: 0, bind: 0, nin: 0, inp: std::ptr::null(), nc: 1, col: &c, res: std::ptr::null(), depth: &dp, np: 0, pres: std::ptr::null() };
        let dep = SubDep { src: !0, dst: 0, ss: 0x400 | 0x100, ds: 0x400 | 0x100, sa: 0, da: 0x100 | 0x400, flags: 0 };   // espera o semáforo de aquisição
        let ri = RpInfo { st: 38, next: std::ptr::null(), flags: 0, na: 2, att: at.as_ptr(), ns: 1, sub: &sub, nd: 1, dep: &dep };
        chk((self.d.create_rp)(self.dev, &ri, std::ptr::null(), &mut self.rp), "vkCreateRenderPass")
    }

    /// (Re)cria swapchain, profundidade, framebuffers, semáforos de fim e o buffer de captura. Chamado na criação e ao redimensionar.
    unsafe fn make_swap(&mut self) -> Result<(), String> {
        let (i, d, dev) = (&*(&self.i as *const I), &*(&self.d as *const D), self.dev);   // I/D nunca mudam depois de criados
        (d.wait_idle)(dev); self.free_swap(false);
        let mut caps = [0u32; 13]; chk((i.surf_caps)(self.pd, self.surf, &mut caps), "capabilities")?;
        let ext = if caps[2] != u32::MAX { (caps[2], caps[3]) } else { (self.want.0.clamp(caps[4].max(1), caps[6].max(1)), self.want.1.clamp(caps[5].max(1), caps[7].max(1))) };
        if ext.0 == 0 || ext.1 == 0 { return Err("Vulkan: janela com tamanho 0".into()) }   // minimizada: o chamador tenta de novo no próximo quadro
        let min = if caps[1] == 0 { caps[0] + 1 } else { (caps[0] + 1).min(caps[1]) };
        let alpha = [1u32, 2, 4, 8].into_iter().find(|a| caps[11] & a != 0).unwrap_or(1);
        let pre = if caps[9] & 1 != 0 { 1 } else { caps[10] };   // identidade: o compositor gira (celular em paisagem)
        let si = SwapInfo { st: 1000001000, next: std::ptr::null(), flags: 0, surf: self.surf, min, fmt: self.fmt, space: 0, ext: [ext.0, ext.1], layers: 1, usage: 0x10 | 0x1, share: 0, nqf: 0, qf: std::ptr::null(),
            pre, alpha, mode: self.mode, clipped: 1, old: 0 };
        chk((d.create_swap)(dev, &si, std::ptr::null(), &mut self.sc), "vkCreateSwapchainKHR")?;
        let mut n = 0; (d.get_images)(dev, self.sc, &mut n, std::ptr::null_mut()); self.imgs = vec![0; n as usize]; (d.get_images)(dev, self.sc, &mut n, self.imgs.as_mut_ptr());
        // profundidade
        let ii = ImgInfo { st: 14, next: std::ptr::null(), flags: 0, ty: 1, fmt: self.dfmt, ext: [ext.0, ext.1, 1], mips: 1, layers: 1, samples: 1, tiling: 0, usage: 0x20, share: 0, nqf: 0, qf: std::ptr::null(), layout: 0 };
        chk((d.create_image)(dev, &ii, std::ptr::null(), &mut self.depth[0]), "depth image")?;
        let mut r: MemReq = std::mem::zeroed(); (d.img_reqs)(dev, self.depth[0], &mut r);
        self.depth[1] = self.gpu_alloc(&r, 1)?; chk((d.bind_image)(dev, self.depth[0], self.depth[1], 0), "bind depth")?;
        let vi = |img: N, fmt: u32, aspect: u32| ViewInfo { st: 15, next: std::ptr::null(), flags: 0, img, ty: 1, fmt, comp: [0; 4], range: [aspect, 0, 1, 0, 1] };
        chk((d.create_view)(dev, &vi(self.depth[0], self.dfmt, 2), std::ptr::null(), &mut self.depth[2]), "depth view")?;
        let sem = SyncInfo { st: 9, next: std::ptr::null(), flags: 0 };
        for k in 0..n as usize {
            let (mut v, mut f, mut s) = (0, 0, 0);
            chk((d.create_view)(dev, &vi(self.imgs[k], self.fmt, 1), std::ptr::null(), &mut v), "view")?; self.views.push(v);
            let at = [v, self.depth[2]];
            chk((d.create_fb)(dev, &FbInfo { st: 37, next: std::ptr::null(), flags: 0, rp: self.rp, na: 2, att: at.as_ptr(), w: ext.0, h: ext.1, layers: 1 }, std::ptr::null(), &mut f), "framebuffer")?; self.fbs.push(f);
            chk((d.create_sem)(dev, &sem, std::ptr::null(), &mut s), "semaphore")?; self.done.push(s);
        }
        // buffer de captura (leitura do quadro p/ testes)
        let bi = BufInfo { st: 12, next: std::ptr::null(), flags: 0, size: ext.0 as u64 * ext.1 as u64 * 4, usage: 0x2, share: 0, nqf: 0, qf: std::ptr::null() };
        chk((d.create_buffer)(dev, &bi, std::ptr::null(), &mut self.cap.0), "capture buffer")?;
        let mut r: MemReq = std::mem::zeroed(); (d.buf_reqs)(dev, self.cap.0, &mut r);
        self.cap.1 = self.gpu_alloc(&r, 2 | 4)?; chk((d.bind_buffer)(dev, self.cap.0, self.cap.1, 0), "bind capture")?; chk((d.map)(dev, self.cap.1, 0, u64::MAX, 0, &mut self.cap.2), "map capture")?;
        self.ext = ext; self.dirty = false; Ok(())
    }

    unsafe fn free_swap(&mut self, all: bool) {
        let (d, dev) = (&self.d, self.dev);
        for f in self.fbs.drain(..) { (d.destroy_fb)(dev, f, std::ptr::null()) }
        for v in self.views.drain(..) { (d.destroy_view)(dev, v, std::ptr::null()) }
        for s in self.done.drain(..) { (d.destroy_sem)(dev, s, std::ptr::null()) }
        if self.depth[2] != 0 { (d.destroy_view)(dev, self.depth[2], std::ptr::null()); (d.destroy_image)(dev, self.depth[0], std::ptr::null()); (d.free_mem)(dev, self.depth[1], std::ptr::null()); self.depth = [0; 3] }
        if self.cap.0 != 0 { (d.destroy_buffer)(dev, self.cap.0, std::ptr::null()); (d.free_mem)(dev, self.cap.1, std::ptr::null()); self.cap = (0, 0, std::ptr::null_mut()) }
        if self.sc != 0 { (d.destroy_swap)(dev, self.sc, std::ptr::null()); self.sc = 0 }
        if all { (d.destroy_rp)(dev, self.rp, std::ptr::null()) }
    }

    /// O próximo `render` também copia o quadro p/ a CPU (leia com `read` depois). Só p/ testes/capturas.
    /// Nº de malhas residentes na GPU (métrica/testes).
    pub fn cached(&self) -> usize { self.meshes.len() }
    pub fn capture_next(&mut self) { self.capture = true }
    /// Quadro capturado: ARGB de cima p/ baixo, como `Soft::framebuffer`. Espera a GPU terminar.
    pub fn read(&mut self) -> (u32, u32, Vec<u32>) {
        unsafe { (self.d.wait_idle)(self.dev); }
        let n = self.ext.0 as usize * self.ext.1 as usize;
        let px = unsafe { std::slice::from_raw_parts(self.cap.2 as *const u32, n) };   // BGRA8 little-endian = 0xAARRGGBB
        (self.ext.0, self.ext.1, px.iter().map(|p| p | 0xFF00_0000).collect())
    }
}

impl Backend for Vk {
    fn name(&self) -> &'static str { "vulkan" }
    fn info(&self) -> String { self.info.clone() }
    fn native_present(&self) -> bool { true }
    fn resident(&self, id: u64) -> bool { id != 0 && self.meshes.contains_key(&id) }
    fn forget(&mut self, ids: &[u64]) { for id in ids { if let Some(m) = self.meshes.remove(id) { self.dead.push((self.frame, m)) } } }   // só libera quando nenhum quadro em voo pode usar
    fn resize(&mut self, w: u32, h: u32) { if (w, h) != self.want { self.want = (w.max(1), h.max(1)); self.dirty = true } }
    fn new_surface(&mut self, make: &mut dyn FnMut(usize, *const c_void) -> u64) { unsafe {
        let d = &*(&self.d as *const D); (d.wait_idle)(self.dev); self.free_swap(false); self.sc = 0;
        if self.surf != 0 { (self.i.destroy_surface)(self.inst, self.surf, std::ptr::null()); }
        self.surf = make(self.inst, crate::dl::sym(self.lib, "vkGetInstanceProcAddr")); self.dirty = true;
    } }
    fn render(&mut self, l: &DrawList) -> usize { unsafe {
        if self.surf == 0 { return 0 }
        let (d, dev) = (&*(&self.d as *const D), self.dev);
        if self.dirty || self.sc == 0 { if self.make_swap().is_err() { return 0 } }
        let f = &*(&self.fr[self.cur] as *const Frame);
        (d.wait_fences)(dev, 1, &f.fence, 1, u64::MAX);
        let mut idx = 0;
        let r = (d.acquire)(dev, self.sc, u64::MAX, f.avail, 0, &mut idx);
        if r == OUT_OF_DATE { self.dirty = true; return 0 } if r < 0 { return 0 }
        let fr = self.frame; let (dead, keep): (Vec<_>, Vec<_>) = std::mem::take(&mut self.dead).into_iter().partition(|(s, _)| s + FRAMES as u64 <= fr);
        self.dead = keep; for (_, m) in dead { self.bfree(m) }
        for b in &l.batches {   // malhas estáticas (id != 0): sobem 1 vez e ficam na GPU
            let n = b.indices.len() / 3 * 3;
            if b.id == 0 || b.vertices.is_empty() || n == 0 || self.meshes.contains_key(&b.id) { continue }
            let (vlen, len) = (b.vertices.len() * 24, b.vertices.len() * 24 + n * 4);
            if let Some((blk, off)) = self.balloc(len) {
                let p = self.blocks[blk].ptr.add(off);
                std::ptr::copy_nonoverlapping(b.vertices.as_ptr() as *const u8, p, vlen); std::ptr::copy_nonoverlapping(b.indices.as_ptr() as *const u8, p.add(vlen), n * 4);
                self.meshes.insert(b.id, Mesh { blk, off, vlen, n });
            }
        }
        let need: usize = l.batches.iter().filter(|b| !self.meshes.contains_key(&b.id) || b.id == 0).map(|b| b.vertices.len() * 24 + b.indices.len() * 4 + 8).sum();
        if need > self.arena[self.cur].cap {   // cresce o arena deste quadro (a GPU já terminou de usá-lo: fence acima)
            let a = &self.arena[self.cur]; (d.destroy_buffer)(dev, a.buf, std::ptr::null()); (d.free_mem)(dev, a.mem, std::ptr::null());
            let cap = (need * 3 / 2).next_power_of_two();
            match self.mkbuf(cap as u64, 0x80 | 0x40, 2 | 4) { Ok((buf, mem, ptr)) => self.arena[self.cur] = Arena { buf, mem, ptr, cap }, Err(_) => { self.dirty = true; return 0 } }
        }
        (d.reset_fences)(dev, 1, &f.fence); (d.reset_cmd)(f.cmd, 0);
        (d.begin_cmd)(f.cmd, &CmdBegin { st: 42, next: std::ptr::null(), flags: 1, inh: std::ptr::null() });
        let clear = [SKY, [1.0, 0.0, 0.0, 0.0]];   // cor; profundidade 1.0 / stencil 0
        (d.cmd_begin_rp)(f.cmd, &RpBegin { st: 43, next: std::ptr::null(), rp: self.rp, fb: self.fbs[idx as usize], area: [0, 0, self.ext.0, self.ext.1], nc: 2, clear: clear.as_ptr() }, 0);
        let mut tris = 0;
        let mip = (rc_core::settings::get().mips && rc_core::settings::perf() < 3) as u8 as f32;
        let (w, h) = (self.ext.0, self.ext.1);
        (d.cmd_viewport)(f.cmd, 0, 1, &[0.0, 0.0, w as f32, h as f32, 0.0, 1.0]); (d.cmd_scissor)(f.cmd, 0, 1, &[0, 0, w, h]);
        (d.cmd_bind_ds)(f.cmd, 0, self.lay, 0, 1, &self.set, 0, std::ptr::null());
        let (ar, mut off, mut last) = (&self.arena[self.cur], 0usize, usize::MAX);
        let ident = colmajor(&[[1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0], [0.0, 0.0, 0.0, 1.0]]);
        for b in &l.batches {
            let cm = if b.id != 0 { self.meshes.get(&b.id).copied() } else { None };
            let n = cm.map_or(b.indices.len() / 3 * 3, |m| m.n); if (cm.is_none() && b.vertices.is_empty()) || n == 0 { continue }
            let k = match b.pipeline { Pipeline::Translucent | Pipeline::Water => 1, Pipeline::Ui => 2, _ => 0 };
            if k != last { (d.cmd_bind_pipe)(f.cmd, 0, self.pipes[k]); last = k }
            let (buf, vb, ib) = if let Some(m) = cm { (self.blocks[m.blk].buf, m.off, m.off + m.vlen) } else {
                let (vb, vlen) = (off, b.vertices.len() * 24); let ib = vb + vlen;   // 24·n é múltiplo de 4: índices u32 alinhados
                std::ptr::copy_nonoverlapping(b.vertices.as_ptr() as *const u8, ar.ptr.add(vb), vlen);
                std::ptr::copy_nonoverlapping(b.indices.as_ptr() as *const u8, ar.ptr.add(ib), n * 4); off = ib + n * 4; (ar.buf, vb, ib) };
            // push constants: m (y invertido: NDC do Vulkan é y p/ baixo) · vp · ui · tx (textura; translúcido/UI não usam) · cut (recorte alfa) · dia · névoa · cor · mip
            let mut pc = [0f32; 28];
            if k == 2 { pc[..16].copy_from_slice(&ident) } else {
                let mut m = *(if b.pipeline == Pipeline::Hand { &l.hand_proj } else { &l.view_proj }); m[1] = m[1].map(|v| -v); pc[..16].copy_from_slice(&colmajor(&m)) }
            pc[16] = w as f32; pc[17] = h as f32; pc[18] = (k == 2) as u8 as f32; pc[19] = (k == 0 || b.pipeline == Pipeline::Water) as u8 as f32; pc[20] = matches!(b.pipeline, Pipeline::Cutout | Pipeline::Ghost) as u8 as f32;
            // mesmas regras do `Gl::state`
            pc[21] = if matches!(b.pipeline, Pipeline::Ui | Pipeline::Translucent | Pipeline::Entity | Pipeline::Ghost | Pipeline::Hand) { 1.0 } else { l.day };
            let fog = match b.pipeline { Pipeline::Ui | Pipeline::Hand => [0.0; 2], Pipeline::Translucent if l.fog[1] > 0.0 => [180.0, 300.0], _ => l.fog };
            pc[22..24].copy_from_slice(&fog); pc[24..27].copy_from_slice(&l.fog_rgb); pc[27] = mip;
            (d.cmd_push)(f.cmd, self.lay, 0x11, 0, 112, pc.as_ptr() as *const c_void);
            (d.cmd_bind_vb)(f.cmd, 0, 1, &buf, &(vb as u64)); (d.cmd_bind_ib)(f.cmd, buf, ib as u64, 1);
            for (s, e) in b.ranges(n) { (d.cmd_draw)(f.cmd, (e - s) as u32, 1, s as u32, 0, 0); tris += (e - s) / 3; }
        }
        (d.cmd_end_rp)(f.cmd);
        if std::mem::take(&mut self.capture) {   // copia o quadro (PRESENT_SRC -> TRANSFER_SRC -> buffer -> PRESENT_SRC)
            let bar = |sa, da, old, new| ImgBarrier { st: 45, next: std::ptr::null(), sa, da, old, new, sqf: !0, dqf: !0, img: self.imgs[idx as usize], range: [1, 0, 1, 0, 1] };
            let b1 = bar(0x100, 0x800, 1000001002, 6); (d.cmd_barrier)(f.cmd, 0x400, 0x1000, 0, 0, std::ptr::null(), 0, std::ptr::null(), 1, &b1);
            let cp = BufImgCopy { off: 0, row: 0, hgt: 0, sub: [1, 0, 0, 1], io: [0; 3], ie: [self.ext.0, self.ext.1, 1] };
            (d.cmd_img2buf)(f.cmd, self.imgs[idx as usize], 6, self.cap.0, 1, &cp);
            let b2 = bar(0x800, 0, 6, 1000001002); (d.cmd_barrier)(f.cmd, 0x1000, 0x2000, 0, 0, std::ptr::null(), 0, std::ptr::null(), 1, &b2);
        }
        (d.end_cmd)(f.cmd);
        let (stage, done) = (0x400u32, self.done[idx as usize]);
        let si = Submit { st: 4, next: std::ptr::null(), nw: 1, wait: &f.avail, stage: &stage, nc: 1, cmd: &f.cmd, ns: 1, sig: &done };
        if (d.submit)(self.q, 1, &si, f.fence) < 0 { return 0 }
        let pi = PresentInfo { st: 1000001001, next: std::ptr::null(), nw: 1, wait: &done, ns: 1, sc: &self.sc, idx: &idx, res: std::ptr::null_mut() };
        let r = (d.present)(self.q, &pi); if r == OUT_OF_DATE || (r == 1000001003 && !cfg!(target_os = "android")) { self.dirty = true }
        self.cur = (self.cur + 1) % FRAMES; self.frame += 1; tris
    } }
}

impl Drop for Vk { fn drop(&mut self) { unsafe {
    (self.d.wait_idle)(self.dev); self.free_swap(true);
    for f in self.fr.drain(..) { (self.d.destroy_fence)(self.dev, f.fence, std::ptr::null()); (self.d.destroy_sem)(self.dev, f.avail, std::ptr::null()) }
    let (d, dev, n0) = (&self.d, self.dev, std::ptr::null());
    for b in self.blocks.drain(..) { (self.d.destroy_buffer)(self.dev, b.buf, std::ptr::null()); (self.d.free_mem)(self.dev, b.mem, std::ptr::null()) }
    for a in self.arena.drain(..) { (d.destroy_buffer)(dev, a.buf, n0); (d.free_mem)(dev, a.mem, n0) }
    for p in self.pipes { if p != 0 { (d.destroy_pipe)(dev, p, n0) } }
    if self.lay != 0 { (d.destroy_layout)(dev, self.lay, n0) } if self.dpool != 0 { (d.destroy_dpool)(dev, self.dpool, n0) } if self.dsl != 0 { (d.destroy_dsl)(dev, self.dsl, n0) }
    if self.sampler != 0 { (d.destroy_sampler)(dev, self.sampler, n0) }
    if self.tex[0] != 0 { (d.destroy_view)(dev, self.tex[2], n0); (d.destroy_image)(dev, self.tex[0], n0); (d.free_mem)(dev, self.tex[1], n0) }
    (self.d.destroy_pool)(self.dev, self.pool, std::ptr::null()); (self.d.destroy_device)(self.dev, std::ptr::null());
    (self.i.destroy_surface)(self.inst, self.surf, std::ptr::null()); (self.i.destroy_instance)(self.inst, std::ptr::null());
    let _ = self.lib;
} } }
