//! AMD FSR Frame Generation in place of DLSS Frame Generation
//! (`VICTORY_FRAMEGEN=fsr`): any Direct3D 12 GPU, an RTX 3060 too.
//!
//! The FidelityFX SDK (2.x, MIT; the signed DLLs under AMD's own licence) is
//! loaded at run time from `VICTORY_FSR_DIR` (`amd_fidelityfx_loader_dx12.dll`
//! with `amd_fidelityfx_framegeneration_dx12.dll` beside it); nothing of AMD's
//! is in this repository. The inputs are DLSS Frame Generation's: the depth,
//! motion vectors and camera of the last upscaling submitted before a present
//! (the title's own FidelityFX upscaling runs; it is only noted). Our swap
//! chain is the SDK's frame interpolation swap chain, made for our window on
//! our queue; before each present the frame generation context is configured
//! for it and, when an upscaling was submitted since the last present, its
//! prepare pass is recorded into a list of ours and sent ahead of the present
//! on the same queue. The swap chain then presents a generated frame between
//! two of ours.
//!
//! The interface is not a plane of its own here: generated frames warp it.

use super::*;
use windows::Win32::Foundation::{HANDLE, HWND};
use windows::Win32::Graphics::Dxgi::Common::*;

type Ctx = *mut c_void;
type FnCreate = unsafe extern "C" fn(*mut Ctx, *mut Header, *const c_void) -> u32;
type FnConfigure = unsafe extern "C" fn(*mut Ctx, *const Header) -> u32;
type FnDispatch = unsafe extern "C" fn(*mut Ctx, *const Header) -> u32;

/// The loader DLL looked for in `VICTORY_FSR_DIR`.
const LOADER: &str = "amd_fidelityfx_loader_dx12.dll";

// Structure types (ffx_api.h: effect | sub-id; the DX12 backend is 0).
const CREATE_BACKEND_DX12: u64 = 0x2;
const CREATE_SWAPCHAIN_FOR_HWND_DX12: u64 = 0x3_0006;
const CREATE_SWAPCHAIN_VERSION_DX12: u64 = 0x3_000b;
const CREATE_FRAMEGENERATION: u64 = 0x2_0001;
const CREATE_FRAMEGENERATION_VERSION: u64 = 0x2_000e;
const CONFIGURE_FRAMEGENERATION: u64 = 0x2_0002;
const DISPATCH_PREPARE_V2: u64 = 0x2_000c;
/// FFX_FRAMEGENERATION_SWAPCHAIN_DX12_VERSION 4.0.0 and
/// FFX_FRAMEGENERATION_VERSION 4.0.2 (major << 22 | minor << 12 | patch).
const SWAPCHAIN_VERSION: u32 = 4 << 22;
const FRAMEGENERATION_VERSION: u32 = 4 << 22 | 2;

// FfxApiCreateContextFramegenerationFlags.
const FG_DISPLAY_RESOLUTION_MOTION_VECTORS: u32 = 1 << 1;
const FG_MOTION_VECTORS_JITTER_CANCELLATION: u32 = 1 << 2;
const FG_DEPTH_INVERTED: u32 = 1 << 3;
const FG_DEPTH_INFINITE: u32 = 1 << 4;
const FG_HIGH_DYNAMIC_RANGE: u32 = 1 << 5;

#[repr(C)]
struct Header {
    ty: u64,
    next: *mut Header,
}

impl Header {
    fn new(ty: u64) -> Header {
        Header { ty, next: std::ptr::null_mut() }
    }
}

#[repr(C)]
struct CreateBackendDx12 {
    header: Header,
    device: *mut c_void,
}

#[repr(C)]
struct CreateVersion {
    header: Header,
    version: u32,
}

#[repr(C)]
struct CreateSwapChainForHwnd {
    header: Header,
    swapchain: *mut *mut c_void,
    hwnd: *mut c_void,
    desc: *const DXGI_SWAP_CHAIN_DESC1,
    fullscreen: *const c_void,
    factory: *mut c_void,
    queue: *mut c_void,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct Dims {
    width: u32,
    height: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct Coords {
    x: f32,
    y: f32,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct Rect {
    left: i32,
    top: i32,
    width: i32,
    height: i32,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct ResourceDesc {
    ty: u32,
    format: u32,
    width: u32,
    height: u32,
    depth: u32,
    mips: u32,
    flags: u32,
    usage: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct Resource {
    resource: *mut c_void,
    desc: ResourceDesc,
    state: u32,
}

impl Resource {
    fn empty() -> Resource {
        Resource { resource: std::ptr::null_mut(), desc: ResourceDesc::default(), state: 0 }
    }
}

#[repr(C)]
struct CreateFrameGeneration {
    header: Header,
    flags: u32,
    display: Dims,
    max_render: Dims,
    back_buffer_format: u32,
}

type FgCallback = unsafe extern "C" fn(*mut c_void, *mut c_void) -> u32;

#[repr(C)]
struct ConfigureFrameGeneration {
    header: Header,
    swap_chain: *mut c_void,
    present_callback: *const c_void,
    present_context: *mut c_void,
    fg_callback: Option<FgCallback>,
    fg_context: *mut c_void,
    enabled: bool,
    allow_async: bool,
    hudless: Resource,
    flags: u32,
    only_generated: bool,
    rect: Rect,
    frame_id: u64,
}

#[repr(C)]
struct PrepareV2 {
    header: Header,
    frame_id: u64,
    flags: u32,
    command_list: *mut c_void,
    render: Dims,
    jitter: Coords,
    motion_scale: Coords,
    frame_ms: f32,
    reset: bool,
    near: f32,
    far: f32,
    fov_y: f32,
    meters: f32,
    depth: Resource,
    motion: Resource,
    position: [f32; 3],
    up: [f32; 3],
    right: [f32; 3],
    forward: [f32; 3],
}

struct Ffx {
    _library: Library,
    create: FnCreate,
    configure: FnConfigure,
    dispatch: FnDispatch,
}

// SAFETY: the loader's functions are free-threaded; the module stays loaded.
unsafe impl Send for Ffx {}
unsafe impl Sync for Ffx {}

static FFX: OnceLock<Ffx> = OnceLock::new();

/// Whether `VICTORY_FRAMEGEN=fsr` asks for FSR Frame Generation.
pub fn asked() -> bool {
    std::env::var("VICTORY_FRAMEGEN").is_ok_and(|v| v.trim().eq_ignore_ascii_case("fsr"))
}

/// Loads the SDK's loader from `dir` (its Authenticode signature checked).
pub fn load(dir: &Path) -> Result<(), String> {
    use windows_sys::Win32::System::LibraryLoader::{GetProcAddress, LOAD_WITH_ALTERED_SEARCH_PATH, LoadLibraryExW};
    let path = std::path::absolute(dir.join(LOADER)).map_err(|e| e.to_string())?;
    if !path.is_file() {
        return Err(format!("no {LOADER} in that folder (VICTORY_FSR_DIR)"));
    }
    verify_signature(&path)?;
    let wide_path = wide(&path);
    // SAFETY: a NUL-terminated path; its own folder is searched for the
    // effect DLLs (the SDK also looks beside the loader itself).
    let module = unsafe { LoadLibraryExW(wide_path.as_ptr(), std::ptr::null_mut(), LOAD_WITH_ALTERED_SEARCH_PATH) };
    if module.is_null() {
        return Err(format!("{LOADER} did not load: {}", std::io::Error::last_os_error()));
    }
    let library = Library(module);
    let get = |name: &CStr| -> Result<*const c_void, String> {
        // SAFETY: a loaded module and a NUL-terminated name.
        unsafe { GetProcAddress(module, name.as_ptr().cast()) }
            .map(|f| f as *const c_void)
            .ok_or_else(|| format!("{LOADER} has no {}", name.to_string_lossy()))
    };
    // SAFETY: the exports have ffx_api.h's signatures.
    let ffx = unsafe {
        Ffx {
            create: std::mem::transmute::<*const c_void, FnCreate>(get(c"ffxCreateContext")?),
            configure: std::mem::transmute::<*const c_void, FnConfigure>(get(c"ffxConfigure")?),
            dispatch: std::mem::transmute::<*const c_void, FnDispatch>(get(c"ffxDispatch")?),
            _library: library,
        }
    };
    let _ = FFX.set(ffx);
    tracing::info!(library = %path.display(), "FSR Frame Generation: the FidelityFX SDK loaded");
    Ok(())
}

/// The frame generation side of our swap chain, while it presents.
struct Run {
    /// The interpolation swap chain's context (kept for the swap chain's life).
    _swap: Box<Ctx>,
    /// The frame generation context (null until the first upscaling) at a
    /// fixed address: the dispatch callback is given it.
    fg: Box<Ctx>,
    swap_chain: *mut c_void,
    /// The swap chain's format, FidelityFX's back buffer format.
    back_buffer_format: u32,
    frame_id: u64,
    last: Option<std::time::Instant>,
    /// Lists for the prepare pass, by turn, with the fence value each was
    /// last sent with.
    lists: Vec<(ID3D12CommandAllocator, ID3D12GraphicsCommandList, u64)>,
    next: usize,
    fence: ID3D12Fence,
    fenced: u64,
}

// SAFETY: used on the presenting thread only, under [`RUN`].
unsafe impl Send for Run {}

static RUN: Mutex<Option<Run>> = Mutex::new(None);
/// Prepare passes sent, in all (the first one is logged).
static SENT: AtomicU64 = AtomicU64::new(0);

/// Our swap chain as the SDK's frame interpolation swap chain for `hwnd`, on
/// `queue`; `None` without FSR Frame Generation.
pub(crate) fn swap_chain(
    factory: &IDXGIFactory2,
    queue: &ID3D12CommandQueue,
    hwnd: HWND,
    desc: &DXGI_SWAP_CHAIN_DESC1,
) -> Option<windows::core::Result<IDXGISwapChain3>> {
    let ffx = FFX.get()?;
    if !FG_READY.load(Acquire) {
        return None;
    }
    let made = (|| {
        let mut swap: Box<Ctx> = Box::new(std::ptr::null_mut());
        let mut raw: *mut c_void = std::ptr::null_mut();
        let mut version = CreateVersion { header: Header::new(CREATE_SWAPCHAIN_VERSION_DX12), version: SWAPCHAIN_VERSION };
        let mut create = CreateSwapChainForHwnd {
            header: Header::new(CREATE_SWAPCHAIN_FOR_HWND_DX12),
            swapchain: &mut raw,
            hwnd: hwnd.0,
            desc,
            fullscreen: std::ptr::null(),
            factory: factory.as_raw(),
            queue: queue.as_raw(),
        };
        create.header.next = std::ptr::from_mut(&mut version.header);
        // SAFETY: filled descriptions that live through the call.
        let code = unsafe { (ffx.create)(&mut *swap, std::ptr::from_mut(&mut create.header), std::ptr::null()) };
        if code != 0 || raw.is_null() {
            return Err(format!("the interpolation swap chain was not made ({code})"));
        }
        // SAFETY: the swap chain's one reference, now ours (IDXGISwapChain4).
        let chain = unsafe { IDXGISwapChain4::from_raw(raw) };
        let swap_chain = chain.as_raw();
        let chain: IDXGISwapChain3 = chain.cast().map_err(|e| e.to_string())?;
        let host = crate::host::host().ok_or("no host device")?;
        // SAFETY: plain object creation.
        let fence: ID3D12Fence = unsafe { host.device.CreateFence(0, D3D12_FENCE_FLAG_NONE) }.map_err(|e| e.to_string())?;
        let mut lists = Vec::new();
        for _ in 0..3 {
            // SAFETY: plain object creation; the list starts closed.
            let (allocator, list) = unsafe {
                let allocator: ID3D12CommandAllocator =
                    host.device.CreateCommandAllocator(D3D12_COMMAND_LIST_TYPE_DIRECT).map_err(|e| e.to_string())?;
                let list: ID3D12GraphicsCommandList = host
                    .device
                    .CreateCommandList(0, D3D12_COMMAND_LIST_TYPE_DIRECT, &allocator, None)
                    .map_err(|e| e.to_string())?;
                list.Close().map_err(|e| e.to_string())?;
                (allocator, list)
            };
            lists.push((allocator, list, 0));
        }
        *RUN.lock().unwrap_or_else(|e| e.into_inner()) = Some(Run {
            _swap: swap,
            fg: Box::new(std::ptr::null_mut()),
            swap_chain,
            back_buffer_format: ffx_format(desc.Format),
            frame_id: 0,
            last: None,
            lists,
            next: 0,
            fence,
            fenced: 0,
        });
        Ok(chain)
    })();
    Some(match made {
        Ok(chain) => {
            tracing::info!(
                width = desc.Width,
                height = desc.Height,
                format = desc.Format.0,
                "FSR Frame Generation: our swap chain is the FidelityFX interpolation swap chain"
            );
            Ok(chain)
        }
        Err(why) => {
            FG_READY.store(false, Release);
            tracing::warn!("FSR Frame Generation stays off: {why}; the swap chain is made as before");
            Err(windows::core::Error::new(windows::Win32::Foundation::E_FAIL, why))
        }
    })
}

/// A Direct3D 12 resource state as FidelityFX names it.
fn ffx_state(d3d: u32) -> u32 {
    const COMMON: u32 = 1 << 0;
    const UAV: u32 = 1 << 1;
    const COMPUTE_READ: u32 = 1 << 2;
    const PIXEL_READ: u32 = 1 << 3;
    const COPY_SRC: u32 = 1 << 4;
    const COPY_DEST: u32 = 1 << 5;
    const DEPTH: u32 = 1 << 9;
    let s = D3D12_RESOURCE_STATES(d3d as i32);
    if d3d == 0 {
        COMMON
    } else if s.contains(D3D12_RESOURCE_STATE_UNORDERED_ACCESS) {
        UAV
    } else if s.contains(D3D12_RESOURCE_STATE_COPY_DEST) {
        COPY_DEST
    } else if s.contains(D3D12_RESOURCE_STATE_DEPTH_WRITE) || s.contains(D3D12_RESOURCE_STATE_DEPTH_READ) && !s.contains(D3D12_RESOURCE_STATE_NON_PIXEL_SHADER_RESOURCE) {
        DEPTH
    } else {
        let mut f = 0;
        if s.contains(D3D12_RESOURCE_STATE_PIXEL_SHADER_RESOURCE) {
            f |= PIXEL_READ;
        }
        if s.contains(D3D12_RESOURCE_STATE_NON_PIXEL_SHADER_RESOURCE) {
            f |= COMPUTE_READ;
        }
        if s.contains(D3D12_RESOURCE_STATE_COPY_SOURCE) {
            f |= COPY_SRC;
        }
        if f == 0 { COMPUTE_READ } else { f }
    }
}

/// A DXGI format as FidelityFX names it (the ones the title's depth, motion
/// vectors and our back buffers come in; 0 for others).
fn ffx_format(format: DXGI_FORMAT) -> u32 {
    match format {
        DXGI_FORMAT_R32G32B32A32_TYPELESS => 1,
        DXGI_FORMAT_R32G32B32A32_FLOAT => 3,
        DXGI_FORMAT_R16G16B16A16_FLOAT => 4,
        DXGI_FORMAT_R16G16B16A16_TYPELESS => 30,
        DXGI_FORMAT_R32G32_FLOAT => 6,
        DXGI_FORMAT_R32G32_TYPELESS => 31,
        DXGI_FORMAT_R8G8B8A8_TYPELESS => 9,
        DXGI_FORMAT_R8G8B8A8_UNORM => 10,
        DXGI_FORMAT_R8G8B8A8_UNORM_SRGB => 12,
        DXGI_FORMAT_B8G8R8A8_TYPELESS => 13,
        DXGI_FORMAT_B8G8R8A8_UNORM => 14,
        DXGI_FORMAT_B8G8R8A8_UNORM_SRGB => 15,
        DXGI_FORMAT_R11G11B10_FLOAT => 16,
        DXGI_FORMAT_R10G10B10A2_UNORM => 17,
        DXGI_FORMAT_R10G10B10A2_TYPELESS => 32,
        DXGI_FORMAT_R16G16_FLOAT => 18,
        DXGI_FORMAT_R16G16_UINT => 19,
        DXGI_FORMAT_R16G16_SINT => 20,
        DXGI_FORMAT_R16G16_TYPELESS => 33,
        DXGI_FORMAT_R16_FLOAT => 21,
        DXGI_FORMAT_R16_UINT => 22,
        DXGI_FORMAT_R16_UNORM | DXGI_FORMAT_D16_UNORM => 23,
        DXGI_FORMAT_R16_TYPELESS => 34,
        DXGI_FORMAT_R32_FLOAT | DXGI_FORMAT_D32_FLOAT => 28,
        DXGI_FORMAT_R32_TYPELESS => 37,
        DXGI_FORMAT_R32_UINT | DXGI_FORMAT_R24G8_TYPELESS | DXGI_FORMAT_D24_UNORM_S8_UINT => 8,
        DXGI_FORMAT_R32G8X24_TYPELESS | DXGI_FORMAT_D32_FLOAT_S8X24_UINT | DXGI_FORMAT_R32_FLOAT_X8X24_TYPELESS => 28,
        DXGI_FORMAT_R8_UNORM => 25,
        _ => 0,
    }
}

/// `texture` in `state` as FidelityFX describes a resource.
fn resource(texture: &ID3D12Resource, d3d_state: u32) -> Resource {
    // SAFETY: a live texture.
    let desc = unsafe { texture.GetDesc() };
    let depth = matches!(desc.Format, DXGI_FORMAT_D16_UNORM | DXGI_FORMAT_D32_FLOAT | DXGI_FORMAT_D24_UNORM_S8_UINT | DXGI_FORMAT_D32_FLOAT_S8X24_UINT);
    let mut usage = if depth { 1 << 2 } else { 0 };
    if desc.Flags.contains(D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS) {
        usage |= 1 << 1;
    }
    Resource {
        resource: texture.as_raw(),
        desc: ResourceDesc {
            ty: 2,
            format: ffx_format(desc.Format),
            width: desc.Width as u32,
            height: desc.Height,
            depth: u32::from(desc.DepthOrArraySize),
            mips: u32::from(desc.MipLevels),
            flags: 0,
            usage,
        },
        state: ffx_state(d3d_state),
    }
}

impl Source {
    /// The texture and the Direct3D 12 state it is in at the present.
    fn texture(&self) -> (ID3D12Resource, u32) {
        match self {
            Source::Host(t) => (t.texture.clone(), t.state.load(Relaxed)),
            Source::Fixed(t, state) => (t.clone(), *state),
        }
    }
}

unsafe extern "C" fn dispatch_generation(params: *mut c_void, context: *mut c_void) -> u32 {
    let Some(ffx) = FFX.get() else { return 1 };
    // SAFETY: the SDK passes the frame generation dispatch description and
    // the context pointer we configured (our boxed frame generation context).
    unsafe { (ffx.dispatch)(context.cast(), params.cast()) }
}

/// Before our present of title frame `frame` (the line's thread): frame
/// generation configured for the swap chain, on when an upscaling was
/// submitted since the last present (its prepare pass sent first).
pub(super) fn present(frame: u64, planes: &Planes<'_>) {
    let Some(ffx) = FFX.get() else { return };
    if !FG_READY.load(Acquire) {
        return;
    }
    if !crate::queue::line_on() {
        once!(warn, "FSR Frame Generation: the line of submissions did not start (VICTORY_ASYNC_SUBMIT=1 or VICTORY_THIN=1); it stays off");
        return;
    }
    let mut guard = RUN.lock().unwrap_or_else(|e| e.into_inner());
    let Some(run) = guard.as_mut() else { return };
    let Some(host) = crate::host::host() else { return };
    let now = std::time::Instant::now();
    let frame_ms = run.last.map_or(33.3, |l| now.duration_since(l).as_secs_f32() * 1000.0);
    run.last = Some(now);
    let fresh = {
        let latest = SUBMITTED.lock().unwrap_or_else(|e| e.into_inner());
        latest
            .as_ref()
            .filter(|n| n.id > PRESENTED_ID.load(Relaxed))
            .map(|n| (n.id, n.depth.clone(), n.motion.clone(), n.camera))
    };
    // The frame generation context: made at the first upscaling, with its
    // flags and sizes.
    if run.fg.is_null()
        && let Some((_, _, _, camera)) = &fresh
    {
        let mut flags = 0;
        if camera.depth_inverted() {
            flags |= FG_DEPTH_INVERTED;
        }
        if camera.display_motion_vectors() {
            flags |= FG_DISPLAY_RESOLUTION_MOTION_VECTORS;
        }
        if camera.flags & plan::FFX_MOTION_VECTORS_JITTER_CANCELLATION != 0 {
            flags |= FG_MOTION_VECTORS_JITTER_CANCELLATION;
        }
        if camera.flags & plan::FFX_DEPTH_INFINITE != 0 {
            flags |= FG_DEPTH_INFINITE;
        }
        if camera.flags & plan::FFX_HIGH_DYNAMIC_RANGE != 0 {
            flags |= FG_HIGH_DYNAMIC_RANGE;
        }
        // (The swap chain's own format: the generated frames are made in it.)
        let format = run.back_buffer_format;
        let mut backend = CreateBackendDx12 { header: Header::new(CREATE_BACKEND_DX12), device: host.device.as_raw() };
        let mut version = CreateVersion { header: Header::new(CREATE_FRAMEGENERATION_VERSION), version: FRAMEGENERATION_VERSION };
        let mut create = CreateFrameGeneration {
            header: Header::new(CREATE_FRAMEGENERATION),
            flags,
            display: Dims { width: planes.size[0], height: planes.size[1] },
            max_render: Dims { width: camera.render[0].max(planes.size[0]), height: camera.render[1].max(planes.size[1]) },
            back_buffer_format: format,
        };
        version.header.next = std::ptr::from_mut(&mut backend.header);
        create.header.next = std::ptr::from_mut(&mut version.header);
        // SAFETY: filled descriptions that live through the call.
        let code = unsafe { (ffx.create)(&mut *run.fg, std::ptr::from_mut(&mut create.header), std::ptr::null()) };
        tracing::info!(
            code,
            flags = format_args!("{flags:#x}"),
            display = ?planes.size,
            render = ?camera.render,
            back_buffer_format = format,
            "FSR Frame Generation: context made"
        );
        if code != 0 {
            *run.fg = std::ptr::null_mut();
            FG_READY.store(false, Release);
            tracing::warn!(code, "FSR Frame Generation stays off: its context was not made");
            return;
        }
    }
    if run.fg.is_null() {
        return;
    }
    run.frame_id += 1;
    let on = fresh.is_some();
    let fg_context: *mut Ctx = &mut *run.fg;
    let configure = ConfigureFrameGeneration {
        header: Header::new(CONFIGURE_FRAMEGENERATION),
        swap_chain: run.swap_chain,
        present_callback: std::ptr::null(),
        present_context: std::ptr::null_mut(),
        fg_callback: Some(dispatch_generation),
        fg_context: fg_context.cast(),
        enabled: on,
        allow_async: false,
        hudless: Resource::empty(),
        flags: 0,
        only_generated: false,
        rect: Rect { left: 0, top: 0, width: planes.size[0] as i32, height: planes.size[1] as i32 },
        frame_id: run.frame_id,
    };
    // SAFETY: a filled configuration for our context.
    let code = unsafe { (ffx.configure)(fg_context, &configure.header) };
    if code != 0 {
        once!(warn, code, "FSR Frame Generation: ffxConfigure failed");
        return;
    }
    let Some((id, depth, motion, camera)) = fresh else {
        FG_OFF.fetch_add(1, Relaxed);
        return;
    };
    PRESENTED_ID.store(id, Relaxed);
    let camera = camera.planes_in_order();
    let (depth, depth_state) = depth.texture();
    let (motion, motion_state) = motion.texture();
    // The prepare pass, in a list of ours sent ahead of the present.
    let slot = run.next;
    run.next = (run.next + 1) % run.lists.len();
    let (allocator, list, sent) = &mut run.lists[slot];
    // SAFETY: the fence and the list's last value; the list is not running
    // once the fence reached it.
    unsafe {
        if run.fence.GetCompletedValue() < *sent {
            let _ = run.fence.SetEventOnCompletion(*sent, HANDLE::default());
        }
        if allocator.Reset().is_err() || list.Reset(&*allocator, None).is_err() {
            once!(warn, "FSR Frame Generation: the prepare list could not be reset");
            return;
        }
    }
    let prepare = PrepareV2 {
        header: Header::new(DISPATCH_PREPARE_V2),
        frame_id: run.frame_id,
        flags: 0,
        command_list: list.as_raw(),
        render: Dims { width: camera.render[0], height: camera.render[1] },
        jitter: Coords { x: camera.jitter[0], y: camera.jitter[1] },
        motion_scale: Coords { x: camera.motion_scale[0], y: camera.motion_scale[1] },
        frame_ms,
        reset: camera.reset,
        near: camera.near,
        far: camera.far,
        fov_y: camera.fov_y,
        meters: 1.0,
        depth: resource(&depth, depth_state),
        motion: resource(&motion, motion_state),
        position: [0.0; 3],
        up: [0.0, 1.0, 0.0],
        right: [1.0, 0.0, 0.0],
        forward: [0.0, 0.0, 1.0],
    };
    // SAFETY: a filled prepare description; the list is open.
    let code = unsafe { (ffx.dispatch)(fg_context, &prepare.header) };
    // SAFETY: the open list, then our queue (the line's submissions are
    // on it before us).
    unsafe {
        let _ = list.Close();
        if code == 0 {
            host.queue().ExecuteCommandLists(&[Some(list.cast::<ID3D12CommandList>().expect("a command list"))]);
            run.fenced += 1;
            *sent = run.fenced;
            let _ = host.queue().Signal(&run.fence, run.fenced);
        }
    }
    if code != 0 {
        once!(warn, code, "FSR Frame Generation: the prepare pass was not recorded");
        return;
    }
    FG_ON.fetch_add(1, Relaxed);
    let all = SENT.fetch_add(1, Relaxed) + 1;
    if all == 1 {
        tracing::info!(
            frame,
            render = ?camera.render,
            display = ?planes.size,
            near = camera.near,
            far = camera.far,
            fov = camera.fov_y,
            jitter = ?camera.jitter,
            motion_scale = ?camera.motion_scale,
            depth_state = format_args!("{depth_state:#x}"),
            motion_state = format_args!("{motion_state:#x}"),
            "FSR Frame Generation: first frame with depth and motion vectors"
        );
    }
}

/// Where FSR Frame Generation stands, for the frame-rate line.
pub(super) fn state() -> &'static str {
    if FFX.get().is_none() {
        return "the FidelityFX SDK is not loaded";
    }
    if !FG_READY.load(Acquire) {
        return "off after an error, see above";
    }
    match RUN.lock().unwrap_or_else(|e| e.into_inner()).as_ref() {
        None => "no interpolation swap chain",
        Some(run) if run.fg.is_null() => "waiting for the title's first FidelityFX upscaling",
        Some(_) => "running",
    }
}
