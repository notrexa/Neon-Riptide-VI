//! The run's numbers on the picture (`VICTORY_PANEL=1`; off by default; F4
//! shows and hides it while our window has the focus), in the upper left
//! corner of what is shown, so that a screenshot carries them.
//!
//! Two looks:
//! - the monitor (`VICTORY_PANEL=1`): frames a second in large digits, a
//!   frame's time, the PC's CPU and the card's load as bars, card and PC
//!   memory;
//! - the diagnostics (`VICTORY_PANEL=full`): white text on a black box with
//!   where a frame's time goes, and what the panel costs itself on the
//!   submitting thread.
//!
//! Made again twice a second from the counters of the frame-rate line,
//! memory and textures; a frame itself only copies the box out of a buffer in
//! the card's memory. Copied onto the swap chain's buffer, behind the title's
//! picture: saved frames and the frame recorder see the title's own.

use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use windows::Win32::Graphics::Direct3D12::*;
use windows::Win32::Graphics::Dxgi::Common::*;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, VK_F4};
use windows_sys::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, GetWindowThreadProcessId};

use super::{Host, HostList, transition};

/// How often the numbers change.
const EVERY: Duration = Duration::from_millis(500);

/// A character's dots, and with the space beside and below it.
const GLYPH: (u32, u32) = (5, 7);
const CELL: (u32, u32) = (6, 9);
/// The diagnostics: characters in a line, lines, and the box's rim in dots.
const COLUMNS: u32 = 40;
const LINES: u32 = 9;
const RIM: u32 = 3;

/// The monitor's size in dots.
const MONITOR: (u32, u32) = (192, 66);

/// The texts are put into one of these in turn: the card reads the others,
/// at most half a second old.
const UPLOADS: usize = 4;

fn asked() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| crate::switch::on("VICTORY_PANEL"))
}

/// `VICTORY_PANEL=full` (or `2`): the diagnostics instead of the monitor.
fn detailed() -> bool {
    static FULL: OnceLock<bool> = OnceLock::new();
    *FULL.get_or_init(|| {
        std::env::var("VICTORY_PANEL")
            .is_ok_and(|v| matches!(v.trim().to_ascii_lowercase().as_str(), "full" | "2" | "detailed"))
    })
}

/// Whether it is shown now.
fn shown() -> &'static AtomicBool {
    static SHOWN: OnceLock<AtomicBool> = OnceLock::new();
    SHOWN.get_or_init(|| AtomicBool::new(asked()))
}

/// F4 was pressed since the last call, with one of our windows in front.
fn pressed() -> bool {
    static DOWN: AtomicBool = AtomicBool::new(false);
    // SAFETY: a plain query.
    let down = unsafe { GetAsyncKeyState(i32::from(VK_F4)) } < 0;
    if DOWN.swap(down, Ordering::Relaxed) || !down {
        return false;
    }
    let mut process = 0;
    // SAFETY: plain queries; room for the answer.
    unsafe { GetWindowThreadProcessId(GetForegroundWindow(), &mut process) };
    process == std::process::id()
}

/// Seven rows of five dots, the leftmost the highest bit.
#[rustfmt::skip]
const fn glyph(c: u8) -> [u8; 7] {
    match c {
        b'0' => [0b01110, 0b10001, 0b10011, 0b10101, 0b11001, 0b10001, 0b01110],
        b'1' => [0b00100, 0b01100, 0b00100, 0b00100, 0b00100, 0b00100, 0b01110],
        b'2' => [0b01110, 0b10001, 0b00001, 0b00110, 0b01000, 0b10000, 0b11111],
        b'3' => [0b11110, 0b00001, 0b00001, 0b01110, 0b00001, 0b00001, 0b11110],
        b'4' => [0b00010, 0b00110, 0b01010, 0b10010, 0b11111, 0b00010, 0b00010],
        b'5' => [0b11111, 0b10000, 0b11110, 0b00001, 0b00001, 0b10001, 0b01110],
        b'6' => [0b00110, 0b01000, 0b10000, 0b11110, 0b10001, 0b10001, 0b01110],
        b'7' => [0b11111, 0b00001, 0b00010, 0b00010, 0b00100, 0b00100, 0b00100],
        b'8' => [0b01110, 0b10001, 0b10001, 0b01110, 0b10001, 0b10001, 0b01110],
        b'9' => [0b01110, 0b10001, 0b10001, 0b01111, 0b00001, 0b00010, 0b01100],
        b'A' => [0b00100, 0b01010, 0b10001, 0b10001, 0b11111, 0b10001, 0b10001],
        b'B' => [0b11110, 0b10001, 0b10001, 0b11110, 0b10001, 0b10001, 0b11110],
        b'C' => [0b01111, 0b10000, 0b10000, 0b10000, 0b10000, 0b10000, 0b01111],
        b'D' => [0b11110, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b11110],
        b'E' => [0b11111, 0b10000, 0b10000, 0b11110, 0b10000, 0b10000, 0b11111],
        b'F' => [0b11111, 0b10000, 0b10000, 0b11110, 0b10000, 0b10000, 0b10000],
        b'G' => [0b01111, 0b10000, 0b10000, 0b10011, 0b10001, 0b10001, 0b01111],
        b'H' => [0b10001, 0b10001, 0b10001, 0b11111, 0b10001, 0b10001, 0b10001],
        b'I' => [0b01110, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b01110],
        b'J' => [0b00111, 0b00010, 0b00010, 0b00010, 0b00010, 0b10010, 0b01100],
        b'K' => [0b10001, 0b10010, 0b10100, 0b11000, 0b10100, 0b10010, 0b10001],
        b'L' => [0b10000, 0b10000, 0b10000, 0b10000, 0b10000, 0b10000, 0b11111],
        b'M' => [0b10001, 0b11011, 0b10101, 0b10101, 0b10001, 0b10001, 0b10001],
        b'N' => [0b10001, 0b11001, 0b11001, 0b10101, 0b10011, 0b10011, 0b10001],
        b'O' => [0b01110, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01110],
        b'P' => [0b11110, 0b10001, 0b10001, 0b11110, 0b10000, 0b10000, 0b10000],
        b'Q' => [0b01110, 0b10001, 0b10001, 0b10001, 0b10101, 0b10010, 0b01101],
        b'R' => [0b11110, 0b10001, 0b10001, 0b11110, 0b10100, 0b10010, 0b10001],
        b'S' => [0b01111, 0b10000, 0b10000, 0b01110, 0b00001, 0b00001, 0b11110],
        b'T' => [0b11111, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100],
        b'U' => [0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01110],
        b'V' => [0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01010, 0b00100],
        b'W' => [0b10001, 0b10001, 0b10001, 0b10101, 0b10101, 0b11011, 0b10001],
        b'X' => [0b10001, 0b10001, 0b01010, 0b00100, 0b01010, 0b10001, 0b10001],
        b'Y' => [0b10001, 0b10001, 0b01010, 0b00100, 0b00100, 0b00100, 0b00100],
        b'Z' => [0b11111, 0b00001, 0b00010, 0b00100, 0b01000, 0b10000, 0b11111],
        b'.' => [0, 0, 0, 0, 0, 0b01100, 0b01100],
        b'/' => [0b00001, 0b00010, 0b00010, 0b00100, 0b01000, 0b01000, 0b10000],
        b'-' => [0, 0, 0, 0b11111, 0, 0, 0],
        b'%' => [0b11001, 0b11010, 0b00010, 0b00100, 0b01000, 0b01011, 0b10011],
        b' ' => [0; 7],
        _ => [0b11111, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b11111],
    }
}

/// The diagnostics box's size in dots.
const fn full_size() -> (u32, u32) {
    (COLUMNS * CELL.0 + 2 * RIM, LINES * CELL.1 + 2 * RIM)
}

/// Pixels to a dot for a picture that high: a 720-line screenshot of it
/// shows one and a third.
fn scale(height: u32) -> u32 {
    (height / 540).max(1)
}

/// Whether a dot of the diagnostics picture of `lines` is white.
fn lit(lines: &[String], x: u32, y: u32) -> bool {
    let (Some(x), Some(y)) = (x.checked_sub(RIM), y.checked_sub(RIM)) else {
        return false;
    };
    if x % CELL.0 >= GLYPH.0 || y % CELL.1 >= GLYPH.1 || x / CELL.0 >= COLUMNS {
        return false;
    }
    let Some(&c) = lines.get((y / CELL.1) as usize).and_then(|l| l.as_bytes().get((x / CELL.0) as usize)) else {
        return false;
    };
    (glyph(c.to_ascii_uppercase())[(y % CELL.1) as usize] >> (GLYPH.0 - 1 - x % CELL.0)) & 1 != 0
}

type Rgb = [u8; 3];

const BLACK: Rgb = [0, 0, 0];
const WHITE: Rgb = [0xFF, 0xFF, 0xFF];
/// The monitor's colours.
const BACK: Rgb = [0x14, 0x16, 0x1E];
const EDGE: Rgb = [0x2E, 0x33, 0x44];
const TRACK: Rgb = [0x2C, 0x30, 0x3E];
const MUTED: Rgb = [0xA4, 0xAC, 0xBC];
const CPU_COLOUR: Rgb = [0x3D, 0xC8, 0xF0];
const GPU_COLOUR: Rgb = [0x5E, 0xD6, 0x6A];

/// A picture in dots.
struct Canvas {
    width: u32,
    height: u32,
    dots: Vec<Rgb>,
}

impl Canvas {
    fn new((width, height): (u32, u32), fill: Rgb) -> Canvas {
        Canvas { width, height, dots: vec![fill; (width * height) as usize] }
    }

    fn at(&self, x: u32, y: u32) -> Rgb {
        self.dots[(y * self.width + x) as usize]
    }

    /// A filled rectangle, cut at the picture's edges.
    fn rect(&mut self, x: u32, y: u32, w: u32, h: u32, colour: Rgb) {
        for yy in y..(y + h).min(self.height) {
            for xx in x..(x + w).min(self.width) {
                self.dots[(yy * self.width + xx) as usize] = colour;
            }
        }
    }

    /// `text` from (`x`, `y`), each of a glyph's dots `k` dots each way.
    fn text(&mut self, x: u32, y: u32, text: &str, colour: Rgb, k: u32) {
        for (i, c) in text.bytes().enumerate() {
            let rows = glyph(c.to_ascii_uppercase());
            let left = x + i as u32 * CELL.0 * k;
            for (row, bits) in rows.iter().enumerate() {
                for col in 0..GLYPH.0 {
                    if (bits >> (GLYPH.0 - 1 - col)) & 1 != 0 {
                        self.rect(left + col * k, y + row as u32 * k, k, k, colour);
                    }
                }
            }
        }
    }
}

/// How wide `text` is drawn at `k` dots a glyph dot (no space after the last).
fn text_width(text: &str, k: u32) -> u32 {
    (text.len() as u32 * CELL.0).saturating_sub(CELL.0 - GLYPH.0) * k
}

/// The diagnostics' text as a picture.
fn full_canvas(lines: &[String]) -> Canvas {
    let mut canvas = Canvas::new(full_size(), BLACK);
    for y in 0..canvas.height {
        for x in 0..canvas.width {
            if lit(lines, x, y) {
                canvas.dots[(y * canvas.width + x) as usize] = WHITE;
            }
        }
    }
    canvas
}

/// What the monitor shows.
#[derive(Clone, Copy, Default)]
struct Stats {
    fps: f64,
    ms: f64,
    /// The PC's processors' load, 0 to 100 (unknown at the first look).
    cpu: Option<f64>,
    /// The card's load: the share of the time it was not idle behind us.
    gpu: f64,
    /// Card memory in use and the system's budget for it, in GB.
    vram: (f64, f64),
    /// The PC's memory in use and all of it, in GB.
    ram: (f64, f64),
}

/// The monitor as a picture.
fn monitor_canvas(s: &Stats) -> Canvas {
    let (w, h) = MONITOR;
    let mut c = Canvas::new(MONITOR, BACK);
    // A thin edge.
    c.rect(0, 0, w, 1, EDGE);
    c.rect(0, h - 1, w, 1, EDGE);
    c.rect(0, 0, 1, h, EDGE);
    c.rect(w - 1, 0, 1, h, EDGE);
    const PAD: u32 = 6;

    // Frames a second large, "FPS" and the frame's time on its baseline.
    let fps = format!("{:.0}", s.fps.clamp(0.0, 999.0));
    c.text(PAD, PAD, &fps, WHITE, 3);
    let base = PAD + GLYPH.1 * 3 - GLYPH.1;
    c.text(PAD + text_width(&fps, 3) + 5, base, "FPS", MUTED, 1);
    let ms = format!("{:.1} MS", s.ms.min(9999.0));
    c.text(w - PAD - text_width(&ms, 1), base, &ms, WHITE, 1);

    // CPU and GPU: a label, a bar, the share in the bar's colour.
    let bar = |c: &mut Canvas, y: u32, label: &str, share: Option<f64>, colour: Rgb| {
        c.text(PAD, y, label, MUTED, 1);
        let value = share.map_or_else(|| "--".to_owned(), |v| format!("{:.0}%", v.clamp(0.0, 100.0)));
        let right = w - PAD - text_width("100%", 1);
        let (from, to) = (PAD + text_width("GPU", 1) + 6, right - 6);
        c.rect(from, y + 1, to - from, 5, TRACK);
        if let Some(v) = share {
            let filled = ((to - from) as f64 * v.clamp(0.0, 100.0) / 100.0).round() as u32;
            c.rect(from, y + 1, filled, 5, colour);
        }
        c.text(w - PAD - text_width(&value, 1), y, &value, colour, 1);
    };
    bar(&mut c, 33, "CPU", s.cpu, CPU_COLOUR);
    bar(&mut c, 44, "GPU", Some(s.gpu), GPU_COLOUR);

    // Memory: the card's on the left, the PC's on the right.
    let vram = format!("VRAM {:.1}/{:.1}", s.vram.0, s.vram.1);
    let ram = format!("RAM {:.1}/{:.1}", s.ram.0, s.ram.1);
    c.text(PAD, 55, &vram, MUTED, 1);
    c.text(w - PAD - text_width(&ram, 1), 55, &ram, MUTED, 1);
    c
}

/// A pixel's bytes in a swap chain's format.
fn bytes_per_pixel(format: DXGI_FORMAT) -> Option<usize> {
    match format {
        DXGI_FORMAT_R8G8B8A8_UNORM | DXGI_FORMAT_B8G8R8A8_UNORM | DXGI_FORMAT_R10G10B10A2_UNORM => Some(4),
        DXGI_FORMAT_R16G16B16A16_FLOAT => Some(8),
        _ => None,
    }
}

/// A half of a value from 0 to 1 (smaller than 2^-14 is 0).
fn half(v: f32) -> u16 {
    if v <= 0.0 {
        return 0;
    }
    let bits = v.min(1.0).to_bits();
    let exp = ((bits >> 23) & 0xFF) as i32 - 127 + 15;
    if exp <= 0 {
        return 0;
    }
    ((exp as u16) << 10) | ((bits >> 13) & 0x3FF) as u16
}

/// An opaque colour's bytes in `format` (the first [`bytes_per_pixel`]).
fn encode(format: DXGI_FORMAT, [r, g, b]: Rgb) -> [u8; 8] {
    let mut out = [0; 8];
    match format {
        DXGI_FORMAT_R8G8B8A8_UNORM => out[..4].copy_from_slice(&[r, g, b, 0xFF]),
        DXGI_FORMAT_B8G8R8A8_UNORM => out[..4].copy_from_slice(&[b, g, r, 0xFF]),
        DXGI_FORMAT_R10G10B10A2_UNORM => {
            let ten = |v: u8| u32::from(v) * 1023 / 255;
            let v = ten(r) | ten(g) << 10 | ten(b) << 20 | 3 << 30;
            out[..4].copy_from_slice(&v.to_le_bytes());
        }
        DXGI_FORMAT_R16G16B16A16_FLOAT => {
            // A linear (scRGB) chain: sRGB colours turned linear.
            let linear = |v: u8| (f32::from(v) / 255.0).powf(2.2);
            for (i, v) in [half(linear(r)), half(linear(g)), half(linear(b)), 0x3C00].iter().enumerate() {
                out[i * 2..i * 2 + 2].copy_from_slice(&v.to_le_bytes());
            }
        }
        _ => {}
    }
    out
}

/// The picture as rows of `pitch` bytes, a dot `scale` pixels each way.
fn painted(canvas: &Canvas, scale: u32, format: DXGI_FORMAT, pitch: usize) -> Option<Vec<u8>> {
    let bytes = bytes_per_pixel(format)?;
    let (width, height) = (canvas.width * scale, canvas.height * scale);
    let mut out = vec![0; pitch * height as usize];
    let mut last: Option<(Rgb, [u8; 8])> = None;
    for y in 0..canvas.height {
        let top = pitch * (y * scale) as usize;
        for x in 0..canvas.width {
            let dot = canvas.at(x, y);
            let colour = match last {
                Some((d, c)) if d == dot => c,
                _ => {
                    let c = encode(format, dot);
                    last = Some((dot, c));
                    c
                }
            };
            for i in 0..scale {
                let at = top + (x * scale + i) as usize * bytes;
                out[at..at + bytes].copy_from_slice(&colour[..bytes]);
            }
        }
        for i in 1..scale as usize {
            out.copy_within(top..top + width as usize * bytes, top + i * pitch);
        }
    }
    Some(out)
}

/// The counters read for it. They grow, and go back to 0 with the frame-rate
/// line (right behind a look of ours).
#[derive(Clone, Copy, Default)]
struct Counters([u64; COUNTERS]);

const COUNTERS: usize = 11;

impl Counters {
    fn now() -> Counters {
        use super::{CARD_CLOCK_US, COPY_BACK, PREPARING};
        let get = |a: &std::sync::atomic::AtomicU64| a.load(Ordering::Relaxed);
        #[cfg(feature = "diagnostics")]
        let record_ns = crate::copystat::peek(crate::copystat::C::RecordNs);
        #[cfg(not(feature = "diagnostics"))]
        let record_ns = 0;
        Counters([
            super::worked(),
            get(&CARD_CLOCK_US[0]),
            get(&CARD_CLOCK_US[1]),
            get(&CARD_CLOCK_US[2]),
            get(&PREPARING[3]),
            get(&COPY_BACK[0]),
            get(&COPY_BACK[1]),
            get(&crate::shadow::CARD_STATS[0]),
            crate::draw::dropped_now(),
            record_ns,
            crate::draw::drawn(),
        ])
    }

    /// What came since `before`, per frame.
    fn since(self, before: Counters, frames: f64) -> [f64; COUNTERS] {
        let mut out = [0.0; COUNTERS];
        for (i, out) in out.iter_mut().enumerate() {
            let (was, is) = (before.0[i], self.0[i]);
            *out = if is >= was { is - was } else { is } as f64 / frames;
        }
        out
    }
}

fn process_memory() -> (u64, u64) {
    #[cfg(feature = "diagnostics")]
    {
        crate::copystat::process_memory()
    }
    #[cfg(not(feature = "diagnostics"))]
    {
        use windows_sys::Win32::System::ProcessStatus::{
            K32GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS,
        };
        use windows_sys::Win32::System::Threading::GetCurrentProcess;
        let mut c = PROCESS_MEMORY_COUNTERS {
            cb: size_of::<PROCESS_MEMORY_COUNTERS>() as u32,
            ..Default::default()
        };
        // SAFETY: our own process and a sized structure.
        unsafe { K32GetProcessMemoryInfo(GetCurrentProcess(), &mut c, c.cb) };
        (c.WorkingSetSize as u64, c.PagefileUsage as u64)
    }
}

/// The PC's memory in use and all of it, in bytes.
fn system_memory() -> (u64, u64) {
    use windows_sys::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
    let mut m = MEMORYSTATUSEX { dwLength: size_of::<MEMORYSTATUSEX>() as u32, ..Default::default() };
    // SAFETY: a sized structure.
    if unsafe { GlobalMemoryStatusEx(&mut m) } == 0 {
        return (0, 0);
    }
    (m.ullTotalPhys.saturating_sub(m.ullAvailPhys), m.ullTotalPhys)
}

/// The processors' idle and whole time since the PC started (100 ns units).
fn processor_times() -> Option<(u64, u64)> {
    use windows_sys::Win32::Foundation::FILETIME;
    use windows_sys::Win32::System::Threading::GetSystemTimes;
    let (mut idle, mut kernel, mut user) = (FILETIME::default(), FILETIME::default(), FILETIME::default());
    // SAFETY: room for the three answers.
    if unsafe { GetSystemTimes(&mut idle, &mut kernel, &mut user) } == 0 {
        return None;
    }
    let n = |t: FILETIME| u64::from(t.dwHighDateTime) << 32 | u64::from(t.dwLowDateTime);
    // (The kernel's time holds the idle time.)
    Some((n(idle), n(kernel) + n(user)))
}

/// The diagnostics' text. `c`: [`Counters`] per frame, `ms` a frame's time,
/// `worst` the longest frame's, `cost` what this takes of a frame, in
/// microseconds.
fn text(c: &[f64; COUNTERS], ms: f64, worst: f64, cost: f64, host: &Host) -> Vec<String> {
    let gb = |bytes: u64| bytes as f64 / (1u64 << 30) as f64;
    let (working, private) = process_memory();
    let [budget, used, _, shared] = host.video_memory().unwrap_or_default();
    let idle = (c[1] / 1e3).min(ms);
    vec![
        format!("FPS {:.1}  FRAME {ms:.1} MS  LONGEST {worst:.0}", 1e3 / ms.max(0.001)),
        format!("DRAWS {:.0}  DROPPED {:.0}", c[10], c[8]),
        format!("SUBMIT BUSY {:.1}  WAITS FOR GPU {:.1}", c[0] / 1e3, c[3] / 1e3),
        format!("GPU BUSY {:.1}  IDLE BEHIND US {:.1}", ms - idle, c[2] / 1e3),
        format!("RECORDING {:.0} MS  COPY BACK {:.1}", c[9] / 1e6, c[5] / 1e3),
        format!("MB UP {:.0}  TEXTURES {:.0}  BACK {:.0}", c[7] / 1e6, c[4] / 1e6, c[6] / 1e6),
        format!("RAM {:.1} GB  IN MEMORY {:.1}", gb(private), gb(working)),
        format!("VRAM {:.1}/{:.1} GB  SHARED {:.1}", gb(used), gb(budget), gb(shared)),
        format!("THIS PANEL {:.0} US A FRAME", cost),
    ]
}

/// The buffers of a box of that format, scale and size in dots.
struct Buffers {
    format: DXGI_FORMAT,
    scale: u32,
    /// In dots.
    dots: (u32, u32),
    pitch: u32,
    uploads: Vec<(ID3D12Resource, *mut u8)>,
    card: ID3D12Resource,
    /// The upload written last.
    turn: usize,
    /// It is not in the card's buffer yet.
    fresh: bool,
}

// SAFETY: free-threaded resources, and memory only written under the presenter's lock.
unsafe impl Send for Buffers {}

impl Buffers {
    fn new(host: &Host, format: DXGI_FORMAT, scale: u32, dots: (u32, u32)) -> Option<Buffers> {
        let (width, height) = (dots.0 * scale, dots.1 * scale);
        let pitch = (width * bytes_per_pixel(format)? as u32).next_multiple_of(256);
        let bytes = u64::from(pitch) * u64::from(height);
        let uploads = (0..UPLOADS).map(|_| host.upload_buffer(bytes)).collect::<Option<Vec<_>>>()?;
        let heap = D3D12_HEAP_PROPERTIES {
            Type: D3D12_HEAP_TYPE_DEFAULT,
            ..Default::default()
        };
        let desc = D3D12_RESOURCE_DESC {
            Dimension: D3D12_RESOURCE_DIMENSION_BUFFER,
            Width: bytes,
            Height: 1,
            DepthOrArraySize: 1,
            MipLevels: 1,
            SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
            Layout: D3D12_TEXTURE_LAYOUT_ROW_MAJOR,
            ..Default::default()
        };
        let mut card: Option<ID3D12Resource> = None;
        // SAFETY: plain creation of a buffer.
        unsafe {
            host.device
                .CreateCommittedResource(&heap, D3D12_HEAP_FLAG_NONE, &desc, D3D12_RESOURCE_STATE_COMMON, None, &mut card)
                .ok()?;
        }
        Some(Buffers { format, scale, dots, pitch, uploads, card: card?, turn: 0, fresh: false })
    }

    fn write(&mut self, canvas: &Canvas) {
        let Some(picture) = painted(canvas, self.scale, self.format, self.pitch as usize) else { return };
        self.turn = (self.turn + 1) % UPLOADS;
        // SAFETY: a mapped upload buffer of the picture's size, which the card read a second or more ago.
        unsafe { std::ptr::copy_nonoverlapping(picture.as_ptr(), self.uploads[self.turn].1, picture.len()) };
        self.fresh = true;
    }
}

/// The panel of a presenter.
pub(super) struct Panel {
    since: Instant,
    frames: u32,
    last: Instant,
    worst: f64,
    /// What this took since the last text.
    cost: Duration,
    before: Counters,
    /// The processors' times at the last look.
    processors: Option<(u64, u64)>,
    canvas: Option<Canvas>,
    changed: bool,
    buffers: Option<Buffers>,
    failed: bool,
}

impl Panel {
    pub(super) fn new() -> Panel {
        let now = Instant::now();
        Panel {
            since: now,
            frames: 0,
            last: now,
            worst: 0.0,
            cost: Duration::ZERO,
            before: Counters::default(),
            processors: None,
            canvas: None,
            changed: false,
            buffers: None,
            failed: false,
        }
    }

    /// The processors' load since the last look, 0 to 100.
    fn processor_load(&mut self) -> Option<f64> {
        let now = processor_times()?;
        let before = self.processors.replace(now)?;
        let (idle, all) = (now.0.saturating_sub(before.0), now.1.saturating_sub(before.1));
        (all > 0).then(|| 100.0 * all.saturating_sub(idle) as f64 / all as f64)
    }

    /// A frame was presented; `line`: the counters go back to 0 right behind
    /// this call. (Not shown it asks for the key's state and no more.)
    pub(super) fn frame(&mut self, line: bool) {
        if pressed() {
            shown().fetch_xor(true, Ordering::Relaxed);
        }
        if !shown().load(Ordering::Relaxed) {
            self.frames = 0;
            return;
        }
        let now = Instant::now();
        if self.frames == 0 && now - self.last > 2 * EVERY {
            // (Shown from here on.)
            (self.since, self.last, self.worst, self.before) = (now, now, 0.0, Counters::now());
            self.processors = processor_times();
            self.frames = 0;
        }
        self.frames += 1;
        self.worst = self.worst.max((now - self.last).as_secs_f64() * 1e3);
        self.last = now;
        let elapsed = now - self.since;
        if elapsed < EVERY && !(line && elapsed * 2 >= EVERY) {
            return;
        }
        let Some(host) = super::host() else { return };
        let frames = f64::from(self.frames);
        let counters = Counters::now();
        let c = counters.since(self.before, frames);
        self.before = counters;
        let ms = elapsed.as_secs_f64() * 1e3 / frames;
        self.canvas = Some(if detailed() {
            let cost = self.cost.as_secs_f64() * 1e6 / frames;
            full_canvas(&text(&c, ms, self.worst, cost, host))
        } else {
            let gb = |bytes: u64| bytes as f64 / (1u64 << 30) as f64;
            let [budget, used, _, _] = host.video_memory().unwrap_or_default();
            let (ram_used, ram_all) = system_memory();
            let idle = (c[1] / 1e3).clamp(0.0, ms);
            monitor_canvas(&Stats {
                fps: 1e3 / ms.max(0.001),
                ms,
                cpu: self.processor_load(),
                gpu: if ms > 0.0 { 100.0 * (ms - idle) / ms } else { 0.0 },
                vram: (gb(used), gb(budget)),
                ram: (gb(ram_used), gb(ram_all)),
            })
        });
        self.changed = true;
        (self.since, self.frames, self.worst) = (now, 0, 0.0);
        self.cost = now.elapsed();
    }

    /// Records the copy of the box onto `back`, a buffer of the swap chain of
    /// that size and format in the state to be copied into.
    pub(super) fn draw(
        &mut self,
        host: &Host,
        list: &HostList,
        back: &ID3D12Resource,
        (width, height): (u32, u32),
        format: DXGI_FORMAT,
    ) {
        if !shown().load(Ordering::Relaxed) || self.failed {
            return;
        }
        let Some(canvas) = &self.canvas else { return };
        let began = Instant::now();
        // Not the title's: the frame recorder leaves it out.
        #[cfg(feature = "diagnostics")]
        let _ours = crate::replay::record::unrecorded();
        let scale = scale(height);
        let dots = (canvas.width, canvas.height);
        if self.buffers.as_ref().is_none_or(|b| (b.format, b.scale, b.dots) != (format, scale, dots)) {
            // (What the card may still read stays: a picture's size changes once or twice in a run.)
            std::mem::forget(self.buffers.take());
            self.buffers = Buffers::new(host, format, scale, dots);
            self.failed = self.buffers.is_none();
            self.changed = true;
        }
        let Some(buffers) = &mut self.buffers else { return };
        if std::mem::take(&mut self.changed) {
            buffers.write(canvas);
        }
        let (w, h) = (dots.0 * scale, dots.1 * scale);
        let list = &list.list;
        // SAFETY: an open list and live resources; the box lies within both.
        unsafe {
            if std::mem::take(&mut buffers.fresh) {
                list.CopyResource(&buffers.card, &buffers.uploads[buffers.turn].0);
                list.ResourceBarrier(&[transition(
                    &buffers.card,
                    D3D12_RESOURCE_STATE_COPY_DEST,
                    D3D12_RESOURCE_STATE_COPY_SOURCE,
                )]);
            }
            let from = D3D12_TEXTURE_COPY_LOCATION {
                pResource: std::mem::transmute_copy(&buffers.card),
                Type: D3D12_TEXTURE_COPY_TYPE_PLACED_FOOTPRINT,
                Anonymous: D3D12_TEXTURE_COPY_LOCATION_0 {
                    PlacedFootprint: D3D12_PLACED_SUBRESOURCE_FOOTPRINT {
                        Offset: 0,
                        Footprint: D3D12_SUBRESOURCE_FOOTPRINT {
                            Format: format,
                            Width: w,
                            Height: h,
                            Depth: 1,
                            RowPitch: buffers.pitch,
                        },
                    },
                },
            };
            let to = D3D12_TEXTURE_COPY_LOCATION {
                pResource: std::mem::transmute_copy(back),
                Type: D3D12_TEXTURE_COPY_TYPE_SUBRESOURCE_INDEX,
                Anonymous: D3D12_TEXTURE_COPY_LOCATION_0 { SubresourceIndex: 0 },
            };
            let dst_x = if width > w + 12 { 12 } else { 0 };
            let dst_y = if height > h + 36 { 36 } else { 0 };
            let part = D3D12_BOX {
                left: 0,
                top: 0,
                front: 0,
                right: w.min(width.saturating_sub(dst_x)),
                bottom: h.min(height.saturating_sub(dst_y)),
                back: 1,
            };
            list.CopyTextureRegion(&to, dst_x, dst_y, 0, &from, Some(&part));
        }
        self.cost += began.elapsed();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every character the lines use has its own picture, and no two look
    /// alike.
    #[test]
    fn characters_differ() {
        let used: Vec<u8> = (b'0'..=b'9').chain(b'A'..=b'Z').chain(*b"./-% ").collect();
        for (i, a) in used.iter().enumerate() {
            assert_ne!(glyph(*a), glyph(b'#'), "{} has a picture", *a as char);
            assert!(glyph(*a).iter().all(|row| row >> GLYPH.0 == 0));
            for b in &used[i + 1..] {
                assert_ne!(glyph(*a), glyph(*b), "{} {}", *a as char, *b as char);
            }
        }
    }

    #[test]
    fn a_box_is_painted() {
        let lines = vec!["I".to_owned(), " i".to_owned()];
        let format = DXGI_FORMAT_R10G10B10A2_UNORM;
        let (black, white) = (encode(format, BLACK), encode(format, WHITE));
        assert_eq!(&black[..4], &[0, 0, 0, 0xC0]);
        assert_eq!(&white[..4], &[0xFF; 4]);
        let canvas = full_canvas(&lines);
        for scale in [1, 2, 4] {
            let (width, height) = (canvas.width * scale, canvas.height * scale);
            let pitch = (width * 4).next_multiple_of(256) as usize;
            let picture = painted(&canvas, scale, format, pitch).unwrap();
            assert_eq!(picture.len(), pitch * height as usize);
            let at = |x: u32, y: u32| &picture[y as usize * pitch + x as usize * 4..][..4];
            // The rim is black, the first letter's top row lit in its middle.
            assert_eq!(at(0, 0), &black[..4]);
            assert_eq!(at((RIM + 2) * scale, RIM * scale), &white[..4]);
            assert_eq!(at((RIM + 2) * scale + scale - 1, RIM * scale + scale - 1), &white[..4]);
            assert_eq!(at(RIM * scale, RIM * scale), &black[..4]);
            // Small letters are shown as capitals, a line and a cell on.
            assert_eq!(at((RIM + CELL.0 + 2) * scale, (RIM + CELL.1) * scale), &white[..4]);
            // Nothing past a line's end.
            assert_eq!(at((RIM + CELL.0 * 2 + 2) * scale, (RIM + CELL.1) * scale), &black[..4]);
        }
    }

    #[test]
    fn colours_are_put_in_each_format() {
        let c = [0x10, 0x80, 0xF0];
        assert_eq!(&encode(DXGI_FORMAT_R8G8B8A8_UNORM, c)[..4], &[0x10, 0x80, 0xF0, 0xFF]);
        assert_eq!(&encode(DXGI_FORMAT_B8G8R8A8_UNORM, c)[..4], &[0xF0, 0x80, 0x10, 0xFF]);
        let h = encode(DXGI_FORMAT_R16G16B16A16_FLOAT, WHITE);
        assert_eq!(h, [0, 0x3C, 0, 0x3C, 0, 0x3C, 0, 0x3C]);
        assert_eq!(half(0.5), 0x3800);
        assert_eq!(half(0.0), 0);
    }

    /// The monitor fits its box with any numbers, and its bars fill by the share.
    #[test]
    fn the_monitor_is_drawn() {
        let stats = Stats { fps: 12.0, ms: 84.4, cpu: Some(60.0), gpu: 64.0, vram: (7.2, 11.1), ram: (10.8, 63.9) };
        let c = monitor_canvas(&stats);
        assert_eq!((c.width, c.height), MONITOR);
        assert_eq!(c.at(0, 0), EDGE);
        assert_eq!(c.at(3, 3), BACK);
        // The CPU bar's start is filled, its end is the track.
        let from = 6 + text_width("GPU", 1) + 6;
        let to = MONITOR.0 - 6 - text_width("100%", 1) - 6;
        assert_eq!(c.at(from, 35), CPU_COLOUR);
        assert_eq!(c.at(to - 1, 35), TRACK);
        assert_eq!(c.at(from, 46), GPU_COLOUR);
        // Large and unknown numbers stay inside.
        let wide = Stats { fps: 1e9, ms: 1e9, cpu: None, gpu: 250.0, vram: (99.9, 99.9), ram: (999.9, 999.9) };
        let c = monitor_canvas(&wide);
        assert_eq!(c.dots.len(), (MONITOR.0 * MONITOR.1) as usize);
        assert!(text_width("RAM 999.9/999.9", 1) + text_width("VRAM 99.9/99.9", 1) + 12 < MONITOR.0);
    }

    #[test]
    fn counters_that_went_back_to_nothing_count_from_there() {
        let (mut a, mut b) = (Counters::default(), Counters::default());
        (a.0[0], b.0[0]) = (10, 30);
        (a.0[1], b.0[1]) = (50, 20);
        let c = b.since(a, 10.0);
        assert_eq!((c[0], c[1]), (2.0, 2.0));
    }
}
