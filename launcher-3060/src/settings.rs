//! Launcher settings, presets and the environment they turn into.
//!
//! Every knob here is a `VICTORY_*` environment variable read by VIctory (an Xbox Series compatibility layer).
//! Names and meanings come from the strings inside the VIctory binary and
//! from the original `Play-VIctory.cmd`.

use crate::i18n::Language;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Debug)]
pub enum Console {
    SeriesS,
    SeriesX,
}

impl Console {
    pub fn arg(self) -> &'static str {
        match self {
            Console::SeriesS => "series-s",
            Console::SeriesX => "series-x",
        }
    }
}

/// What upscales the scene (foxhound layer).
#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Debug)]
pub enum Upscaler {
    /// The title's own choice (Series S: FSR4 at 2/3; a custom output: its
    /// own upscaler, VICTORY_UPSCALER=6).
    Own,
    /// The title's FidelityFX path at the mode's scale (VICTORY_FSR_PATH=1).
    Fsr,
    /// NVIDIA DLSS through Streamline (Series X profile; SDK folder needed).
    Dlss,
}

/// How large the scene is drawn, of the output (VICTORY_DLSS_MODE: FSR and
/// DLSS name the modes the same).
#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Debug)]
pub enum UpscaleMode {
    Native,
    Quality,
    Balanced,
    Performance,
    UltraPerformance,
}

impl UpscaleMode {
    pub const ALL: [UpscaleMode; 5] =
        [UpscaleMode::Native, UpscaleMode::Quality, UpscaleMode::Balanced, UpscaleMode::Performance, UpscaleMode::UltraPerformance];

    pub fn env(self) -> &'static str {
        match self {
            UpscaleMode::Native => "dlaa",
            UpscaleMode::Quality => "quality",
            UpscaleMode::Balanced => "balanced",
            UpscaleMode::Performance => "performance",
            UpscaleMode::UltraPerformance => "ultraperformance",
        }
    }

    pub fn title(self) -> &'static str {
        match self {
            UpscaleMode::Native => "Yerel (AA)",
            UpscaleMode::Quality => "Kalite",
            UpscaleMode::Balanced => "Dengeli",
            UpscaleMode::Performance => "Performans",
            UpscaleMode::UltraPerformance => "Ultra perf.",
        }
    }

    /// The scene's share of the output, per side.
    pub fn scale(self) -> f32 {
        match self {
            UpscaleMode::Native => 1.0,
            UpscaleMode::Quality => 1.0 / 1.5,
            UpscaleMode::Balanced => 1.0 / 1.7,
            UpscaleMode::Performance => 0.5,
            UpscaleMode::UltraPerformance => 1.0 / 3.0,
        }
    }
}

/// Frame generation (foxhound layer).
#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Debug)]
pub enum FrameGen {
    Off,
    /// AMD FSR Frame Generation, any GPU (VICTORY_FRAMEGEN=fsr).
    Fsr,
    /// NVIDIA DLSS Frame Generation, RTX 40 or later, with DLSS.
    Dlss,
}

/// How the game's window is shown (VICTORY_DISPLAY).
#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Debug)]
pub enum Display {
    Fullscreen,
    Borderless,
    Windowed,
}

impl Display {
    pub fn env(self) -> &'static str {
        match self {
            Display::Fullscreen => "fullscreen",
            Display::Borderless => "borderless",
            Display::Windowed => "windowed",
        }
    }
}

/// Windows of title memory kept in card memory the CPU writes (VICTORY_WINDOWS_BAR_MB).
#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Debug)]
pub enum RebarWindows {
    /// The layer's own default (VIctory-NVIDIA: 3072 MB on a 16 GB PC; ours: off).
    Auto,
    On,
    Off,
}

/// Which layer runs the game. `Nvidia` and `Both` are kept only so older
/// settings/profile files still deserialize (they run `Ours`).
#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Debug)]
pub enum Layer {
    /// victory.exe: foxhound with our fixes and Leila patches.
    Ours,
    #[serde(alias = "Nvidia")]
    Nvidia,
    #[serde(alias = "Both")]
    Both,
    /// Leonida (github.com/ProjectLeonida/mandy, `d3d12\leonida.exe`), started
    /// through its own `scripts\play-d3d12.ps1` with our content settings
    /// ([`LEONIDA_PASSED`]) as its `-More`.
    Leonida,
}

impl Layer {
    pub fn exe(self) -> Option<&'static str> {
        let _ = self;
        None
    }

    /// A layer that runs: the legacy VIctory-NVIDIA choices are `Ours` now,
    /// `Leonida` stays.
    pub fn current(self) -> Layer {
        match self {
            Layer::Leonida => Layer::Leonida,
            _ => Layer::Ours,
        }
    }
}

/// Our switches Leonida takes, by their `VICTORY_` name: the engine overrides
/// (ported into Leonida's loader as `LEONIDA_*`), the draw cuts, the texture
/// guard, the ambient light and the panel. Leonida's own tuning of its layer
/// (pipelines, copies, threads) is left to its script: foxhound's values for
/// those (`PIPELINE_WAIT_MS=0` and the like) would undo it.
pub const LEONIDA_PASSED: &[&str] = &[
    "VICTORY_LOD_SCALE",
    "VICTORY_SMALL_CULL",
    "VICTORY_VEHICLE_LOD_BIAS",
    "VICTORY_LOW_SHADOWS",
    "VICTORY_LOW_VOLUMETRIC",
    "VICTORY_VOLUMETRIC_QUALITY",
    "VICTORY_TREE_QUALITY",
    "VICTORY_TREE_TESS",
    "VICTORY_FOLIAGE_TIER",
    "VICTORY_GRASS_SHADOWS",
    "VICTORY_SHADOW_EXTRAS",
    "VICTORY_SHADOW_CASCADES",
    "VICTORY_SHADOW_DIST",
    "VICTORY_TESS_LOW",
    "VICTORY_ITER_TIER",
    "VICTORY_RT_POOL_LOW",
    "VICTORY_RING_INIT_GUARD",
    "VICTORY_STREAM_POOL_MB",
    "VICTORY_WORLD_DIST_SCALE",
    "VICTORY_VEHICLE_DENSITY",
    "VICTORY_PED_DENSITY",
    "VICTORY_NO_TREES",
    "VICTORY_NO_SHADOWS",
    "VICTORY_NO_REFLECTIONS",
    "VICTORY_NO_HORIZON_TRAFFIC",
    "VICTORY_NO_CABLES",
    "VICTORY_TEXTURE_GUARD",
    "VICTORY_AMBIENT",
    "VICTORY_AMBIENT_AIR",
    "VICTORY_PANEL",
    // Our measured choice for this CPU: THIN was harmful on the 6-thread Ryzen 5
    // 3500X, while Leonida's script turns it on with six threads (tuned on 12
    // threads). A run with it froze the PC as the world loaded (2026-12-03).
    "VICTORY_THIN",
    "VICTORY_THIN_THREADS",
    // The card windows of the speed pack (512 MB, run on this PC with VIctory)
    // in place of Leonida's own for 16 GB of RAM (up to 3 GB): two Leonida runs
    // with its own froze the PC as the world loaded (2026-12-03).
    "VICTORY_WINDOWS_BAR_MB",
];

/// The script that hands our settings to Leonida's `play-d3d12.ps1`: the
/// launcher gives them as `RIPTIDE_LEONIDA_*` (Leonida's script clears every
/// `LEONIDA_*` it finds before its own), and this makes them its `-More`, which
/// wins over the script's settings and the F1 menu's. ASCII only: Windows
/// PowerShell 5.1 reads a script without a byte-order mark as ANSI.
pub const LEONIDA_START_SCRIPT: &str = r#"# VIRiptide: starts Leonida (mandy) with the launcher's settings. Written by the launcher at each start.
param([string]$Mandy, [string]$Game, [string]$Switches = '', [string]$Dlss = '', [int]$FrameGen = 0)
$ErrorActionPreference = 'Stop'
$more = @{}
Get-ChildItem Env:RIPTIDE_LEONIDA_* | ForEach-Object {
    $more[$_.Name.Substring(8)] = $_.Value
    Remove-Item "Env:$($_.Name)"
}
$launch = @{ Game = $Game; More = $more }
foreach ($s in ($Switches -split ',' | Where-Object { $_.Trim() })) { $launch[$s.Trim()] = $true }
if ($Dlss) { $launch.Dlss = $Dlss }
if ($FrameGen -gt 0) { $launch.FrameGen = $FrameGen }
Write-Host ("VIRiptide -> Leonida: " + (($more.Keys | Sort-Object | ForEach-Object { "$_=$($more[$_])" }) -join ' '))
& (Join-Path $Mandy 'scripts\play-d3d12.ps1') @launch
exit $LASTEXITCODE
"#;

/// The rate the title is told to run at (VICTORY_FRAME_INTERVAL_MS).
#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Debug)]
pub enum FrameRate {
    Title,
    Fps40,
    Fps60,
}

#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Debug)]
pub enum Profile {
    /// Tuned by Antigravity RE for 6c/6t CPUs + 16 GB RAM (Series S, 2048 MB pool, 50% LOD, low traffic/peds, 6-core balance).
    Antigravity,
    /// Tuned for the detected machine (6 cores without SMT).
    ThisPc,
    /// RTX 4060 (8 GB) / Intel i5-13400F (6P + 4E, 16 threads) / 32 GB DDR4.
    Rtx4060,
    /// Any card with 4 GB of video memory (cool_fox's Play-VIctory-4GB.cmd).
    Vram4,
    /// Exactly what `Play-VIctory.cmd pareto-residency` sets.
    Pareto,
    /// The user changed something.
    Custom,
}

impl Profile {
    #[allow(dead_code)]
    pub fn title(self) -> &'static str {
        match self {
            Profile::Antigravity => "Antigravity ayarları",
            Profile::ThisPc => "Bu PC için",
            Profile::Rtx4060 => "RTX 4060 / i5-13400F",
            Profile::Vram4 => "4 GB ekran kartı",
            Profile::Pareto => "Orijinal (pareto)",
            Profile::Custom => "Özel",
        }
    }
    pub fn blurb(self) -> &'static str {
        match self {
            Profile::Antigravity => "Net görüntü + 6 çekirdek CPU / 16 GB RAM dengesi: Series S, DLSS Dengeli, ağaçlar ve gölgeler açık (1024px), 2048 MB RAM havuzu, 7 GB VRAM tavanı, 64 MB doku paketi, %50 uzak LOD, %25 trafik/yaya, 6 çekirdek balance + BVH stub + RT havuzu kısık.",
            Profile::ThisPc => "RTX 3060 / Ryzen 5 3500X / 16 GB'ta test edilen ayarlar: 960×540 iç çözünürlük, küçük doku paketleri, normal öncelik, NVIDIA için güvenli yamalar.",
            Profile::Rtx4060 => "RTX 4060 (8 GB) / i5-13400F / 32 GB için: Series S, FSR4 ile 1080p, 8 GB kartta sorun çıkaran Port 1 kapalı, işler hızlı çekirdeklerde. Henüz o sistemde denenmedi.",
            Profile::Vram4 => "4 GB belleği olan kartlar için (cool_fox'un 4 GB ayarları): Series S, 1280x720, küçük kart tamponları, Port 1 kapalı, dokular gerektikçe. Henüz denenmedi.",
            Profile::Pareto => "Play-VIctory.cmd'nin değerleri, hiçbir şey değiştirilmeden.",
            Profile::Custom => "Kendi ayarların. Bir değeri değiştirdiğinde buraya geçilir.",
        }
    }
}

#[derive(Clone, PartialEq, Serialize, Deserialize, Debug)]
#[serde(default)]
pub struct Settings {
    pub game_dir: String,
    pub emulator_path: String,
    pub cache_dir: String,
    pub console: Console,
    pub profile: Profile,

    // CPU
    pub above_normal_priority: bool,
    pub fast_cores: bool,
    /// 0 = emulator default.
    pub pipeline_workers: u32,
    pub thin: bool,
    /// 0 = emulator default.
    pub thin_threads: u32,
    pub async_submit: bool,
    pub map_threads: u32,

    // Textures / streaming
    pub texture_no_wait: bool,
    pub upload_ahead: bool,
    pub levels_on_demand: bool,
    pub pipeline_book: bool,

    /// VICTORY_JOIN_PARTS=8 when on, 0 when off (NVIDIA: repeats video frames).
    pub join_parts: bool,

    // Renderer ports and guards (newer cool_fox builds; older ones ignore them)
    pub port_guard: bool,
    pub port_journal: bool,
    /// Renderer port 1 (VICTORY_PORT_CONSTANTS): the title's 174 MB constants heap is read by
    /// the card in place: no uploads or fills. Those fills made the submitting
    /// thread wait ~110 ms a frame for the card. Port 5 (CBV) stays off: with it
    /// 8 GB NVIDIA cards dropped road surfaces.
    pub port_constants: bool,
    /// Off writes VICTORY_TEXTURE_GUARD=0 (colour noise on skin otherwise).
    pub texture_guard: bool,
    pub library_store_later: bool,
    /// VICTORY_PIPELINE_WAIT_MS=0: never stall a frame for a pipeline.
    pub pipeline_no_wait: bool,

    // Memory / CPU relief for 16 GB machines
    /// VICTORY_TEXTURE_BUDGET_MB; 0 = the emulator's own (sized from VRAM
    /// only). Every MB the card holds also counts against Windows' commit,
    /// so on 16 GB of RAM an uncapped budget pushes the run into the page
    /// file (measured: 18.8 GB committed, 2,500 hard faults/s).
    pub texture_budget_mb: u32,
    /// VICTORY_D3D12_BACKGROUND=0: the driver's background shader
    /// recompiles off (they ran for minutes on an already full CPU).
    pub no_driver_background: bool,
    /// VICTORY_CARD_AWAKE=1: a compute loop that never lets the card idle
    /// (keeps clocks up). On an RTX 3060 it held the card 78 % busy with
    /// nothing of ours queued, a loading frame took 458 ms and the desktop
    /// froze with it; off unless asked.
    pub card_awake: bool,
    /// VICTORY_TEXTURE_STAGE_MB: texture bytes uploaded per frame; 0 = the
    /// emulator's (128 MB on low-RAM PCs). At 4-5 fps a world's 25,000-texture
    /// backlog drained for minutes; more per frame drains it in fewer frames.
    pub texture_stage_mb: u32,

    // Picture
    /// VICTORY_OUTPUT, one of the title's modes ("" = its own: 3840x2160 on
    /// Series X, drawn at 2560x1440). The render size is 2/3 of it.
    pub output: String,
    /// VICTORY_RENDER_SCALE 0.5-1.0 (Series X); 0 = the title's 2/3.
    pub render_scale: f32,

    // Input
    /// VICTORY_MOUSE=1: mouse moves the camera (right stick), left/right
    /// click are LT/RT, while no gamepad is connected. Holds the cursor in
    /// the window; Alt lets it go.
    pub mouse_look: bool,
    /// VICTORY_MOUSE_SENS (1 = full stick at 150 px per 100 ms).
    pub mouse_sens: f32,
    pub ambient: f32,
    /// "constant:<v>" instead of the frame estimate (no wash-out in doorways).
    pub ambient_constant: bool,
    pub ambient_air: f32,

    // Tools
    pub log_level: String,
    /// 0 = emulator default.
    pub shader_jobs: u32,
    /// 0 = emulator default.
    pub warm_jobs: u32,
    /// Extra environment, "KEY=VALUE" separated by ";" or new lines; set last,
    /// so they win over everything above (diagnostics switches such as
    /// VICTORY_PROFILE).
    pub extra_env: String,
    /// The layer is foxhound (readmet3xt-lab/foxhound, with our fixes on
    /// top): its switch set is added ([`FOXHOUND_FIXED`]), the mouse goes
    /// through its controls file, and Play translates shaders and warms
    /// pipelines first.
    pub foxhound: bool,
    /// AMD FSR Frame Generation (`VICTORY_FRAMEGEN=fsr`, our foxhound layer):
    /// forces the title's FidelityFX path (Series S 1920x1080, whose inputs it
    /// reads) and the line of submissions it presents from.
    pub fsr_framegen: bool,
    /// What upscales the scene, and at what scale.
    pub upscaler: Upscaler,
    pub upscale_mode: UpscaleMode,
    /// Frame generation; `fsr_framegen` above is the older switch for FSR.
    pub framegen: FrameGen,
    /// NVIDIA Streamline SDK's folder (its bin\x64), for DLSS.
    pub streamline_dir: String,
    pub display: Display,
    /// VICTORY_VRAM_BUDGET_MB in GB; 0 = what Windows gives.
    pub vram_limit_gb: u32,
    pub frame_rate: FrameRate,
    /// High priority (above normal is `above_normal_priority`), set on the
    /// running game at once.
    pub high_priority: bool,
    /// Series X: foxhound's native 1440p output (VICTORY_NATIVE_1440P).
    pub native_1440p: bool,
    /// victory-diag.exe beside the launcher (slower; F2 saves the frame).
    pub diag_build: bool,
    /// VICTORY_AMBIENT_SPECULAR=1: stand-in reflections. Off: they gave whole
    /// vehicles green or purple colours (VIctory-NVIDIA 0338ec6, 2026-11-28).
    pub reflection_estimate: bool,
    /// The water's tiled light programs run (VICTORY_WATER_LIGHT). Off, they are
    /// left out: on a 32-lane card they left dark blocks on open water and cost
    /// ~15 ms a frame (VIctory-NVIDIA 35c1560).
    pub water_light: bool,
    /// The switches of VIctory-NVIDIA's perf pack that this layer has: page faults
    /// without the global lock (VICTORY_FAULT_UNLOCKED), 512 MB of windows in
    /// card memory the CPU maps through Resizable BAR (VICTORY_WINDOWS_BAR_MB),
    /// write-combined buffers from 128 KB (VICTORY_WC_NO_BACK_MIN_KB), and the rest
    /// of its "Test D" (priorities, quiet waits, same tables, narrow barriers, CPU
    /// heap, thread counts). Measured there on a Ryzen 5 5500 / RTX 4060, not here;
    /// most of them exist only in the VIctory-NVIDIA-based layers.
    pub perf_pack: bool,
    /// DLSS Frame Generation's shown multiple, 2 to 6 (VICTORY_FRAMEGEN_X; above
    /// 2 is multi frame generation).
    pub framegen_x: u32,
    /// Which layer runs the game.
    pub layer: Layer,
    /// Leonida's folder (the mandy checkout holding `scripts\play-d3d12.ps1`);
    /// empty: a `mandy` folder beside or above the launcher's.
    #[serde(default)]
    pub leonida_dir: String,
    /// The saved profile these settings were loaded from (empty once changed).
    pub active_saved: String,
    /// Shared-memory trials: windows in card memory the CPU writes, the card
    /// copies' CPU side in plain RAM (VICTORY_CARD_CPU_HEAP, VIctory-NVIDIA based),
    /// sends joined across gaps of this many KiB (VICTORY_UM_COALESCE_KB, 0 = off).
    pub rebar_windows: RebarWindows,
    pub card_cpu_heap: bool,
    pub coalesce_kb: u32,
    /// Camera up and down inverted (foxhound's controls file, read live).
    pub invert_y: bool,
    /// The keyboard plays as a pad (foxhound's controls file; off: only a real
    /// pad plays, the mouse too is off).
    pub keyboard: bool,
    /// RAGE 9 engine quality & LOD overrides (ported from VIctory-Hydra, GPL-3.0).
    /// 0.0 / empty / false = untouched (stock).
    pub lod_scale: f32,
    pub small_cull: f32,
    pub vehicle_lod_bias: f32,
    pub low_shadows: String,
    pub low_volumetric: bool,
    /// Reduced-clutter Simple Mode UI (default: true).
    pub simple_mode: bool,
    /// UI language (`Auto` detects the Windows system display language).
    pub language: Language,
    /// Live FPS & telemetry HUD overlay (`VICTORY_PANEL=1`, F4 to toggle).
    pub show_hud: bool,
    /// Skip tree & foliage draws for extra FPS (`VICTORY_NO_TREES=1`).
    pub no_trees: bool,
    /// Skip power & phone line draws (`VICTORY_NO_CABLES=1`).
    #[serde(default)]
    pub no_cables: bool,
    /// Logs the most drawn shaders every 5 s (`VICTORY_DRAW_CENSUS=1`).
    #[serde(default)]
    pub draw_census: bool,
    /// Skip shadow casters / RT shadow traces and drop shadows to 512px 1-cascade (`VICTORY_NO_SHADOWS=1`).
    #[serde(default)]
    pub no_shadows: bool,
    /// Skip mirror re-renders, reflection GBuffer, and SSR passes (`VICTORY_NO_REFLECTIONS=1`).
    #[serde(default)]
    pub no_reflections: bool,
    /// Cut distant horizon traffic shaders, aggressive vehicle LOD bias, and lower subsystem iter tier.
    #[serde(default)]
    pub low_traffic: bool,
    /// LITE: smaller shadow windows and an earlier texture pass for 16 GB RAM.
    #[serde(default)]
    pub ram16: bool,
    /// Ambient + parked vehicle population scale (`VICTORY_VEHICLE_DENSITY`: empty = stock, or `high`/`med`/`low`/`min`/`none`).
    #[serde(default)]
    pub vehicle_density: String,
    /// Ambient + scenario ped population scale (`VICTORY_PED_DENSITY`: empty = stock, or `high`/`med`/`low`/`min`/`none`).
    #[serde(default)]
    pub ped_density: String,
    /// Series S physical streaming pool budget in MiB (`VICTORY_STREAM_POOL_MB`, 0 = stock 3977 MiB, 1536..=3968).
    #[serde(default)]
    pub stream_pool_mb: u32,
    /// Master squared world LOD distance scale (`VICTORY_WORLD_DIST_SCALE`, 0.0 = stock 1.0, 0.10..1.0).
    #[serde(default)]
    pub world_dist_scale: f32,
    /// Close the launcher automatically once the game starts.
    pub close_on_launch: bool,
    /// With `close_on_launch`: open the launcher again once the game ends
    /// (a windowless copy of it waits for the game).
    pub reopen_after_game: bool,
}

impl Default for Settings {
    fn default() -> Self {
        let mut s = Settings {
            game_dir: String::new(),
            emulator_path: String::new(),
            cache_dir: default_cache_dir(),
            console: Console::SeriesS,
            profile: Profile::ThisPc,
            above_normal_priority: true,
            fast_cores: true,
            pipeline_workers: 0,
            thin: true,
            thin_threads: 0,
            async_submit: false,
            map_threads: 1,
            texture_no_wait: true,
            upload_ahead: true,
            levels_on_demand: true,
            pipeline_book: true,
            join_parts: false,
            port_guard: true,
            port_journal: true,
            port_constants: true,
            texture_guard: false,
            library_store_later: true,
            pipeline_no_wait: true,
            texture_budget_mb: 0,
            texture_stage_mb: 0,
            no_driver_background: true,
            card_awake: false,
            output: "1920x1080".into(),
            render_scale: 0.0,
            mouse_look: true,
            mouse_sens: 1.0,
            ambient: 0.8,
            ambient_constant: false,
            ambient_air: 1.5,
            log_level: "warn".into(),
            shader_jobs: 0,
            warm_jobs: 0,
            extra_env: String::new(),
            foxhound: true,
            fsr_framegen: false,
            upscaler: Upscaler::Own,
            upscale_mode: UpscaleMode::Quality,
            framegen: FrameGen::Off,
            streamline_dir: String::new(),
            display: Display::Fullscreen,
            vram_limit_gb: 0,
            frame_rate: FrameRate::Title,
            high_priority: false,
            native_1440p: false,
            diag_build: false,
            reflection_estimate: false,
            water_light: false,
            perf_pack: false,
            framegen_x: 2,
            layer: Layer::Ours,
            leonida_dir: String::new(),
            active_saved: String::new(),
            rebar_windows: RebarWindows::Auto,
            card_cpu_heap: false,
            coalesce_kb: 0,
            invert_y: false,
            keyboard: true,
            lod_scale: 0.0,
            small_cull: 0.0,
            vehicle_lod_bias: 0.0,
            low_shadows: String::new(),
            low_volumetric: false,
            simple_mode: true,
            language: Language::Auto,
            show_hud: true,
            no_trees: false,
            no_cables: false,
            draw_census: false,
            no_shadows: false,
            no_reflections: false,
            low_traffic: false,
            ram16: false,
            vehicle_density: String::new(),
            ped_density: String::new(),
            stream_pool_mb: 0,
            world_dist_scale: 0.0,
            close_on_launch: true,
            reopen_after_game: true,
        };
        s.apply_profile(Profile::ThisPc, 6);
        // Legacy VIctory-NVIDIA layer selections fall back to our foxhound layer.
        s.layer = Layer::Ours;
        s
    }
}

/// Writes to a temporary file beside `path`, then renames it over: a crash
/// midway leaves the old file whole instead of a half-written one.
pub fn write_atomic(path: &Path, data: &[u8]) -> std::io::Result<()> {
    let mut tmp = path.as_os_str().to_owned();
    tmp.push(".tmp");
    let tmp = PathBuf::from(tmp);
    std::fs::write(&tmp, data)?;
    std::fs::rename(&tmp, path).inspect_err(|_| {
        let _ = std::fs::remove_file(&tmp);
    })
}

pub fn default_cache_dir() -> String {
    std::env::var("LOCALAPPDATA")
        .map(|d| format!("{d}\\VIctory\\cache-pareto"))
        .unwrap_or_default()
}

/// Variables the pareto build always sets and the launcher does not expose.
const PARETO_FIXED: &[(&str, &str)] = &[
    ("VICTORY_RELAY", "2"),
    ("VICTORY_WIDE_BACK", "1"),
    ("VICTORY_CARD_REHASH_RUNS", "1"),
    ("VICTORY_JOIN_COPIES", "1"),
    ("VICTORY_INDIRECT_WINDOW", "1"),
    ("VICTORY_RELAY_COPY", "1"),
    ("VICTORY_CARD_STEPS", "2"),
    ("VICTORY_INDIRECT_BATCH", "2"),
    ("VICTORY_SHOW_AFTER", "1"),
    ("VICTORY_CARD_BUFFERS_MIN_KB", "64"),
];

/// foxhound's launcher switch set (launcher\Launcher.cs `Base`, pre.4) beyond
/// [`PARETO_FIXED`]; THIN, JOIN_PARTS, CARD_AWAKE and the texture budget stay
/// with the profile: THIN and CARD_AWAKE were measured harmful on a 6-thread
/// Ryzen 5 3500X with 16 GB.
const FOXHOUND_FIXED: &[(&str, &str)] = &[
    ("VICTORY_WC_NO_BACK", "1"),
    ("VICTORY_WC_NO_BACK_MIN_KB", "1024"),
    ("VICTORY_SOFT_VIEWS", "copies"),
    ("VICTORY_TEXTURE_POOL", "1"),
    ("VICTORY_RIPE_BLOCKS", "0"),
    ("VICTORY_TEXTURE_CATCHUP", "0"),
    ("VICTORY_TEXTURE_STAGE_MS", "16"),
    ("VICTORY_PRELUDE_UPLOADS", "1"),
    ("VICTORY_SHOW_NEW_LATER", "1"),
    ("VICTORY_POOL_SMALL", "0"),
    ("VICTORY_TABLED_REREAD", "1"),
    ("VICTORY_QUEUE_HOST_TEXTURES", "0"),
    ("VICTORY_TEXSPK_PASS_MS", "8"),
    ("VICTORY_PASSES_HOT", "1"),
    ("VICTORY_HEAP_SYNC_FIRST", "1"),
    ("VICTORY_SYNC_IN_PLACE", "1"),
    ("VICTORY_SPANS_QUICK", "1"),
    ("VICTORY_SYNC_FINE", "1"),
    ("VICTORY_HEAP_SYNC_AT_SUBMIT", "1"),
    ("VICTORY_HELPER_PRIORITY", "1"),
    // (VICTORY_AMBIENT_SPECULAR: the reflection estimate, now a setting, off by default.)
    ("VICTORY_EARLY_DEPTH", "1"),
    ("VICTORY_LEAVE_OUT", "02384a60fda6f2d0,731a39171b568298"),
];

/// Switches that do not change a shader's translation (foxhound's
/// `NotOfShaders`, and ours of the same kind): left out of the stamp that
/// decides whether Play translates the shaders again.
const NOT_OF_SHADERS: &[&str] = &[
    "VICTORY_DLSS", "VICTORY_DLSS_MODE", "VICTORY_FRAMEGEN", "VICTORY_FSR_DIR", "VICTORY_PRELOAD_DLLS", "VICTORY_FSR_PATH", "VICTORY_NATIVE_1440P", "VICTORY_ASYNC_SUBMIT", "VICTORY_LAUNCHER_KEYS", "VICTORY_STREAMLINE_DIR", "VICTORY_VRAM_BUDGET_MB",
    "VICTORY_FRAME_INTERVAL_MS", "VICTORY_RECORD", "VICTORY_LOG", "VICTORY_GAME_DIR", "VICTORY_LEVELS_ON_DEMAND",
    "VICTORY_RIPE_BLOCKS", "VICTORY_AMBIENT", "VICTORY_AMBIENT_AIR", "VICTORY_AMBIENT_SPECULAR", "VICTORY_DISPLAY",
    "VICTORY_CONTROLS_FILE", "VICTORY_CACHE_DIR", "VICTORY_CAPTION", "VICTORY_TEXTURE_STAGE_MB", "VICTORY_PROFILE", "VICTORY_PANEL", "VICTORY_NO_TREES", "VICTORY_NO_CABLES", "VICTORY_DRAW_CENSUS",
    "VICTORY_NO_SHADOWS", "VICTORY_NO_REFLECTIONS", "VICTORY_MIRROR_AMBIENT", "VICTORY_NO_HORIZON_TRAFFIC",
    "VICTORY_LOW_SHADOWS", "VICTORY_SHADOW_CASCADES", "VICTORY_SHADOW_DIST", "VICTORY_SHADOW_EXTRAS", "VICTORY_GRASS_SHADOWS",
    "VICTORY_TREE_QUALITY", "VICTORY_TREE_TESS", "VICTORY_FOLIAGE_TIER", "VICTORY_ITER_TIER", "VICTORY_TESS_LOW",
    "VICTORY_MIP_BIAS", "VICTORY_WORLD_DIST_SCALE", "VICTORY_LOD_SCALE", "VICTORY_SMALL_CULL", "VICTORY_VEHICLE_LOD_BIAS",
    "VICTORY_VEHICLE_DENSITY", "VICTORY_PED_DENSITY", "VICTORY_STREAM_POOL_MB",
    // Frame generation's multiple and process priority/core placement: run-time only.
    "VICTORY_FRAMEGEN_X", "VICTORY_PROCESS_PRIORITY", "VICTORY_FAST_CORES", "VICTORY_HELPER_PRIORITY",
    "VICTORY_WINDOW_KB", "VICTORY_WINDOW_TAILS", "VICTORY_EARLY_TEXTURES_MS",
];

/// Whether switch `k` leaves shader translations as they are.
pub fn not_of_shaders(k: &str) -> bool {
    NOT_OF_SHADERS.iter().any(|n| n.eq_ignore_ascii_case(k))
}

/// foxhound's keyboard and mouse file (`VICTORY_CONTROLS_FILE`).
/// The stand-in pad's functions as foxhound's controls file names them
/// (`victory-hle` gameinput.rs `FUNCTIONS`).
const PAD_FUNCTIONS: [&str; 24] = [
    "menu", "view", "a", "b", "x", "y", "up", "down", "left", "right", "lb", "rb", "ls", "rs", "lt", "rt",
    "move_up", "move_down", "move_left", "move_right", "look_up", "look_down", "look_left", "look_right",
];

pub fn controls_file() -> PathBuf {
    let base = std::env::var("LOCALAPPDATA").unwrap_or_else(|_| ".".into());
    Path::new(&base).join("VIctory").join("controls.txt")
}

impl Settings {
    /// Overwrites the tunable values with a preset. `logical_cores` sizes the
    /// worker pools of the "this PC" preset.
    pub fn apply_profile(&mut self, p: Profile, logical_cores: u32) {
        // Shared pareto base.
        self.above_normal_priority = true;
        self.high_priority = false;
        self.fast_cores = true;
        self.async_submit = false;
        self.map_threads = 1;
        self.texture_no_wait = true;
        self.upload_ahead = true;
        self.levels_on_demand = true;
        self.ambient = 0.8;
        self.ambient_air = 1.5;
        self.log_level = "warn".into();
        self.stream_pool_mb = 0;
        self.world_dist_scale = 0.0;
        self.vehicle_density.clear();
        self.ped_density.clear();
        match p {
            Profile::Antigravity => {
                self.console = Console::SeriesS;
                self.thin = false;
                self.join_parts = false;
                self.port_guard = true;
                self.port_journal = true;
                self.port_constants = true;
                self.texture_guard = false;
                self.library_store_later = true;
                self.pipeline_no_wait = true;
                self.ambient_constant = true;
                self.texture_budget_mb = 0;
                self.texture_stage_mb = 64;
                self.no_driver_background = true;
                self.card_awake = false;
                self.above_normal_priority = false;
                self.output = String::new();
                self.render_scale = 0.0;
                self.upscaler = Upscaler::Dlss;
                self.upscale_mode = UpscaleMode::Balanced;
                self.framegen = FrameGen::Off;
                self.vram_limit_gb = 7;
                // Keep visuals sharp: never leave destructive low-poly/no-tree/no-shadow flags stuck on.
                self.no_shadows = false;
                self.low_shadows = "1024".into();
                self.no_reflections = false;
                self.no_trees = false;
                self.no_cables = false;
                self.low_volumetric = false;
                self.lod_scale = 0.0;
                self.small_cull = 0.0;
                self.vehicle_lod_bias = 0.0;
                self.low_traffic = false;
                // Pure CPU & RAM optimizations without blurring textures.
                self.stream_pool_mb = 2048;
                self.world_dist_scale = 0.50;
                self.vehicle_density = "low".into();
                self.ped_density = "low".into();
                self.extra_env = "VICTORY_CPU_AFFINITY=balance\nVICTORY_DSTORAGE_WORKERS=3\nVICTORY_BVH_STUB=1\nVICTORY_COPY_SCOPED=1\nVICTORY_RT_POOL_LOW=1".into();
                self.foxhound = true;
                let small = logical_cores <= 8;
                self.pipeline_workers = if small { 2 } else { 0 };
                self.thin_threads = if small { 2 } else { 0 };
                self.pipeline_book = true;
                self.shader_jobs = 0;
                self.warm_jobs = if small { 4 } else { 0 };
            }
            Profile::Pareto => {
                self.thin = true;
                self.join_parts = true;
                self.port_guard = false;
                self.port_journal = false;
                self.port_constants = false;
                self.texture_guard = true;
                self.library_store_later = false;
                self.pipeline_no_wait = false;
                self.ambient_constant = false;
                self.texture_budget_mb = 0;
                self.no_driver_background = false;
                self.card_awake = true;
                self.texture_stage_mb = 0;
                self.extra_env = String::new();
                self.output = String::new();
                self.render_scale = 0.0;
                self.pipeline_workers = 0;
                self.thin_threads = 0;
                self.pipeline_book = false;
                self.shader_jobs = 0;
                self.warm_jobs = 0;
            }
            Profile::ThisPc => {
                // NVIDIA defaults of the newer cool_fox Play-VIctory.cmd: the
                // async paths draw people without head skin and repeat video
                // frames on GeForce; ports 6 and 7 save 2-5 ms and are safe.
                self.thin = false;
                self.join_parts = false;
                self.port_guard = true;
                self.port_journal = true;
                self.port_constants = true;
                self.texture_guard = false;
                self.library_store_later = true;
                self.pipeline_no_wait = true;
                self.ambient_constant = true;
                // 16 GB machines: cap what the card holds (it is charged to
                // commit one for one) and keep the driver's recompiles off
                // the CPU.
                // 4 GB: 3 GB held textures back; 6 GB with 384 MB a frame ran the
                // card and the PC out of memory (E_OUTOFMEMORY, device removed).
                self.texture_budget_mb = 0; // adaptive staging now guards memory; a cap held textures back
                // Texture packets: 823 MB staged in one frame of a world load ran
                // the PC out of memory; 128 MB a frame, no catch-up (64 MB left
                // water and faces waiting; out-of-memory is now waited out).
                self.texture_stage_mb = 128;
                self.no_driver_background = true;
                self.card_awake = false;
                // Normal priority: above it the desktop froze while the game paged.
                self.above_normal_priority = false;
                // Series S with the title's own upscaler: 1280x720 out, drawn at
                // 960x540 (0.75). FSR4 at 1080p was sharper but about 15% slower
                // in the world on an RTX 3060 / Ryzen 5 3500X.
                self.output = "1280x720".into();
                self.render_scale = 0.75;
                // The submission waited 24% of its time for the descriptor sync
                // and 11% for two compare threads (profile of 2026-11-27).
                // foxhound's own descriptor sync and compare threads replace our early
                // sync (VICTORY_HEAP_SYNC_EARLY) and WIDE_THREADS=3 tries.
                self.extra_env = String::new();
                self.foxhound = true;
                // Leave room for the title's own threads: with 6 threads and no
                // SMT, default pools (sized from the core count) compete with
                // the game thread and show up as stutter.
                let small = logical_cores <= 8;
                self.pipeline_workers = if small { 2 } else { 0 };
                self.thin_threads = if small { 2 } else { 0 };
                // Record pipelines so "warm" can prebuild them later.
                self.pipeline_book = true;
                self.shader_jobs = 0;
                self.warm_jobs = if small { 4 } else { 0 };
            }
            Profile::Rtx4060 => {
                // Not tried on that machine yet: the RTX 3060 findings, with
                // what the README says of 8 GB NVIDIA cards.
                self.console = Console::SeriesS; // less memory than Series X; 8 GB on the card
                self.above_normal_priority = false;
                self.fast_cores = true; // 13400F: keep our threads on its six P cores
                self.thin = false; // NVIDIA: heads without skin
                self.join_parts = false;
                self.port_guard = true;
                self.port_journal = true;
                self.port_constants = false; // 8 GB NVIDIA: C++ exception #15 (README)
                self.texture_guard = false;
                self.library_store_later = true;
                self.pipeline_no_wait = true;
                self.ambient_constant = true;
                self.texture_budget_mb = 0;
                self.texture_stage_mb = 128;
                self.no_driver_background = true;
                self.card_awake = false;
                // FSR4 at 1080p: the faster CPU leaves room for the sharper picture.
                self.output = String::new();
                self.render_scale = 0.0;
                // 16 threads: the pools size themselves.
                self.pipeline_workers = 0;
                self.thin_threads = 0;
                self.pipeline_book = true;
                self.shader_jobs = 0;
                self.warm_jobs = 0;
                self.extra_env = String::new();
                self.foxhound = true;
            }
            Profile::Vram4 => {
                // cool_fox Play-VIctory-4GB.cmd (2026-11-29): small buffers on the card,
                // ports 1 and 5 off (8 GB NVIDIA cards already threw with port 1),
                // texture levels only as held. Not tried here (an RTX 3060 has 12 GB).
                self.console = Console::SeriesS;
                self.above_normal_priority = false;
                self.thin = false;
                self.join_parts = false;
                self.port_guard = true;
                self.port_journal = true;
                self.port_constants = false;
                self.texture_guard = false;
                self.library_store_later = true;
                self.pipeline_no_wait = true;
                self.ambient_constant = true;
                self.texture_budget_mb = 0;
                self.texture_stage_mb = 64;
                self.no_driver_background = true;
                self.card_awake = false;
                self.output = "1280x720".into();
                self.render_scale = 0.67;
                self.upscaler = Upscaler::Own;
                self.framegen = FrameGen::Off;
                self.vram_limit_gb = 0;
                let small = logical_cores <= 8;
                self.pipeline_workers = if small { 2 } else { 0 };
                self.thin_threads = if small { 2 } else { 0 };
                self.pipeline_book = true;
                self.shader_jobs = 0;
                self.warm_jobs = if small { 4 } else { 0 };
                self.extra_env = "VICTORY_CARD_BUFFERS_MB=256;VICTORY_CARD_BUFFERS_MIN_KB=4096;VICTORY_PORT_CBV=0".into();
                self.foxhound = true;
            }
            Profile::Custom => {}
        }
        self.profile = p;
    }

    pub fn emulator(&self, launcher_dir: &Path) -> PathBuf {
        if !self.emulator_path.trim().is_empty() {
            return PathBuf::from(self.emulator_path.trim());
        }
        // The diagnostics build, when asked for, there, and not older than the
        // layer beside it (an old one lacks what the layer has: FSR, the F1 menu).
        if self.diag_build {
            let modified = |p: &Path| std::fs::metadata(p).and_then(|m| m.modified()).ok();
            for dir in launcher_dir.ancestors().take(5) {
                let p = dir.join("victory-diag.exe");
                if p.exists() {
                    let main = modified(&dir.join("victory.exe"));
                    if main.is_none() || modified(&p) >= main {
                        return p;
                    }
                    break;
                }
            }
        }
        if let Some(name) = self.layer.exe() {
            for dir in launcher_dir.ancestors().take(5) {
                let p = dir.join(name);
                if p.exists() {
                    return p;
                }
            }
        }
        // A newer build from source (victory.exe) wins over the shipped release.
        const NAMES: [&str; 2] = ["victory.exe", "victory-3d-rtx-pareto-residency.exe"];
        // Next to the launcher, or above it when it runs from
        // <Launcher>\victory-launcher\target\release\.
        for dir in launcher_dir.ancestors().take(5) {
            for name in NAMES {
                let p = dir.join(name);
                if p.exists() {
                    return p;
                }
            }
        }
        launcher_dir.join(NAMES[1])
    }

    pub fn game_exe(&self) -> PathBuf {
        Path::new(self.game_dir.trim()).join("game_scarlett_master.exe")
    }

    /// Leonida's folder: the one set, else the first `mandy` holding its
    /// start script beside `base` or in a folder above it.
    pub fn leonida_dir(&self, base: &Path) -> Option<PathBuf> {
        let has_script = |dir: &Path| dir.join("scripts").join("play-d3d12.ps1").is_file();
        if !self.leonida_dir.trim().is_empty() {
            return Some(PathBuf::from(self.leonida_dir.trim()));
        }
        base.ancestors().take(4).map(|dir| dir.join("mandy")).find(|dir| has_script(dir))
    }

    /// Our settings Leonida takes ([`LEONIDA_PASSED`]), by their `LEONIDA_`
    /// names, from [`Settings::env`] (and so from `extra_env` too).
    pub fn leonida_more(&self) -> Vec<(String, String)> {
        let mut out: Vec<(String, String)> = Vec::new();
        for (k, v) in self.env() {
            if LEONIDA_PASSED.contains(&k.as_str()) {
                let name = format!("LEONIDA_{}", &k["VICTORY_".len()..]);
                out.retain(|(n, _)| *n != name);
                out.push((name, v));
            }
        }
        out
    }

    /// The switches of Leonida's `play-d3d12.ps1` for these settings: the
    /// console, the frame generation and the window (comma-separated), its
    /// `-Dlss` mode (empty: its own choice) and its `-FrameGen` multiple (0: none).
    pub fn leonida_switches(&self) -> (String, String, u32) {
        let mut switches = Vec::new();
        if self.console == Console::SeriesS {
            switches.push("SeriesS");
        }
        if self.display == Display::Fullscreen {
            switches.push("Fullscreen");
        }
        let mut frame_gen = 0;
        match self.framegen {
            FrameGen::Off => switches.push("NoFrameGen"),
            FrameGen::Fsr => switches.push("FsrFrameGen"),
            FrameGen::Dlss => frame_gen = self.framegen_x.clamp(2, 6),
        }
        let dlss = match (self.upscaler, self.upscale_mode) {
            (Upscaler::Dlss, UpscaleMode::Balanced) => "balanced",
            (Upscaler::Dlss, UpscaleMode::Performance) => "performance",
            (Upscaler::Dlss, UpscaleMode::UltraPerformance) => "ultra",
            (Upscaler::Dlss, _) => "quality",
            _ => "",
        };
        (switches.join(","), dlss.to_string(), frame_gen)
    }

    /// The full environment for the emulator, in a stable order.
    pub fn env(&self) -> Vec<(String, String)> {
        let b = |v: bool| if v { "1" } else { "0" }.to_string();
        let mut e: Vec<(String, String)> = PARETO_FIXED
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect();
        let mut put = |k: &str, v: String| e.push((k.to_string(), v));

        put("VICTORY_GAME_DIR", self.game_dir.trim().to_string());
        if !self.cache_dir.trim().is_empty() {
            put("VICTORY_CACHE_DIR", self.cache_dir.trim().to_string());
        }
        if !self.above_normal_priority {
            put("VICTORY_PROCESS_PRIORITY", "normal".into());
        }
        put("VICTORY_FAST_CORES", b(self.fast_cores));
        if self.pipeline_workers > 0 {
            put("VICTORY_PIPELINE_WORKERS", self.pipeline_workers.to_string());
        }
        put("VICTORY_THIN", b(self.thin));
        if self.thin && self.thin_threads > 0 {
            put("VICTORY_THIN_THREADS", self.thin_threads.to_string());
        }
        if self.async_submit {
            put("VICTORY_ASYNC_SUBMIT", "1".into());
        }
        put("VICTORY_MAP_THREADS", self.map_threads.max(1).to_string());
        put("VICTORY_TEXTURE_NO_WAIT", b(self.texture_no_wait));
        put("VICTORY_UPLOAD_AHEAD", b(self.upload_ahead));
        put("VICTORY_LEVELS_ON_DEMAND", b(self.levels_on_demand));
        if self.pipeline_book {
            put("VICTORY_PIPELINE_BOOK", "1".into());
        }
        put("VICTORY_JOIN_PARTS", if self.join_parts { "8" } else { "0" }.into());
        put("VICTORY_PORT_GUARD", b(self.port_guard));
        put("VICTORY_PORT_JOURNAL", b(self.port_journal));
        put("VICTORY_PORT_CONSTANTS", b(self.port_constants));
        if !self.texture_guard {
            put("VICTORY_TEXTURE_GUARD", "0".into());
        }
        if self.library_store_later {
            put("VICTORY_LIBRARY_STORE_LATER", "1".into());
        }
        if self.pipeline_no_wait {
            put("VICTORY_PIPELINE_WAIT_MS", "0".into());
        }
        if self.texture_budget_mb > 0 {
            put("VICTORY_TEXTURE_BUDGET_MB", self.texture_budget_mb.to_string());
        }
        if self.card_awake {
            put("VICTORY_CARD_AWAKE", "1".into());
        }
        if self.no_driver_background {
            put("VICTORY_D3D12_BACKGROUND", "0".into());
        }
        if self.texture_stage_mb > 0 {
            put("VICTORY_TEXTURE_STAGE_MB", self.texture_stage_mb.to_string());
        }
        // Series S upscales with the title's FSR4, whose shipped tables only
        // take a 1920x1080 output ("maxUpscaleSize must be 1920x1080;
        // received 1280x720", then a panic), at a fixed 2/3. Asked for
        // another size or scale there, the title is given its own upscaler
        // instead (VICTORY_UPSCALER=6, as Series X uses), whose output size
        // is free and whose scale VICTORY_RENDER_SCALE sets.
        // FSR Frame Generation reads the inputs of the title's FidelityFX
        // upscaling, which only the FSR4 path at 1920x1080 runs.
        // FSR modes and FSR Frame Generation use the title's FidelityFX
        // path, which on Series S only the FSR4 path at 1920x1080 runs.
        let ffx = self.fidelityfx_path();
        let custom = !ffx
            && ((!self.output.trim().is_empty() && self.output.trim() != "1920x1080")
                || (0.5..=1.0).contains(&self.render_scale));
        if self.console == Console::SeriesX && self.native_1440p && self.foxhound {
            // foxhound's own 1440p output: it sets the display mode itself.
            put("VICTORY_NATIVE_1440P", "1".into());
        } else if self.console == Console::SeriesS && !custom {
            put("VICTORY_OUTPUT", "1920x1080".into());
        } else {
            if self.console == Console::SeriesS {
                put("VICTORY_UPSCALER", "6".into());
            }
            if !self.output.trim().is_empty() {
                put("VICTORY_OUTPUT", self.output.trim().to_string());
            }
            if (0.5..=1.0).contains(&self.render_scale) {
                put("VICTORY_RENDER_SCALE", format!("{:.3}", self.render_scale));
            }
        }
        if self.mouse_look {
            put("VICTORY_MOUSE", "1".into());
            put("VICTORY_MOUSE_SENS", format!("{:.2}", self.mouse_sens));
        }
        let amb = format!("{:.2}", self.ambient);
        put(
            "VICTORY_AMBIENT",
            if self.ambient_constant { format!("constant:{amb}") } else { amb },
        );
        put("VICTORY_AMBIENT_AIR", format!("{:.2}", self.ambient_air));
        put("VICTORY_LOG", self.log_level.clone());
        if self.foxhound {
            // Keyboard and mouse go through foxhound's controls file.
            e.retain(|(k, _)| k != "VICTORY_MOUSE" && k != "VICTORY_MOUSE_SENS");
            for (k, v) in FOXHOUND_FIXED {
                e.retain(|(name, _)| name != k);
                e.push((k.to_string(), v.to_string()));
            }
            e.push(("VICTORY_CONTROLS_FILE".into(), controls_file().display().to_string()));
            // F1 in the game's window: our in-game menu (a "victory-key F1" line).
            e.push(("VICTORY_LAUNCHER_KEYS".into(), "1".into()));
        }
        if self.foxhound {
            let mut set = |k: &str, v: &str| {
                e.retain(|(name, _)| name != k);
                e.push((k.to_string(), v.to_string()));
            };
            let mode = self.effective_mode().env();
            let (upscaler, framegen) = (self.upscaler, self.framegen);
            match upscaler {
                Upscaler::Own => {}
                Upscaler::Fsr => {
                    set("VICTORY_FSR_PATH", "1");
                    set("VICTORY_DLSS_MODE", mode);
                }
                Upscaler::Dlss => {
                    set("VICTORY_DLSS", "1");
                    set("VICTORY_DLSS_MODE", mode);
                    if !self.streamline_dir.trim().is_empty() {
                        set("VICTORY_STREAMLINE_DIR", self.streamline_dir.trim());
                    }
                }
            }
            if framegen != FrameGen::Off {
                // Frame generation's state and counts are info lines: kept in the
                // log whatever its level.
                let level = self.log_level.clone();
                set("VICTORY_LOG", &format!("{level},victory_gpu::streamline=info,victory_gpu::host=info,victory_hle::modules::fidelityfx=info"));
            }
            match framegen {
                FrameGen::Off => {}
                FrameGen::Fsr => set("VICTORY_FRAMEGEN", "fsr"),
                FrameGen::Dlss => {
                    set("VICTORY_FRAMEGEN", "1");
                    set("VICTORY_FRAMEGEN_X", &self.framegen_x.clamp(2, 6).to_string());
                    // DLSS Frame Generation comes through Streamline whatever
                    // upscales: without the folder the layer looked in its own
                    // default and left frame generation off (2026-12-03, FSR and
                    // the title's own upscaler chosen).
                    if !self.streamline_dir.trim().is_empty() {
                        set("VICTORY_STREAMLINE_DIR", self.streamline_dir.trim());
                    }
                }
            }
            if framegen != FrameGen::Off {
                // The scene's scale on the FidelityFX path, and the line of
                // submissions frame generation presents from.
                set("VICTORY_DLSS_MODE", mode);
                if !self.thin {
                    set("VICTORY_ASYNC_SUBMIT", "1");
                }
            }
            set("VICTORY_DISPLAY", self.display.env());
            if self.perf_pack {
                set("VICTORY_FAULT_UNLOCKED", "1");
                set("VICTORY_WINDOWS_BAR_MB", "512");
                set("VICTORY_WC_NO_BACK_MIN_KB", "128");
                set("VICTORY_WC_NO_BACK", "1");
                set("VICTORY_CARD_ROOM_FOR_TARGETS_MB", "1536");
                set("VICTORY_CARD_CPU_HEAP", "1");
                // Leila 0010: small placed copies and fills go on without waiting for every flight.
                set("VICTORY_PLACED_TITLE", "1");
                set("VICTORY_FILL_TITLE", "1");
                // Memory-class copy-back filter (skips noncoherent/gpu-ro shader write copy-back).
                set("VICTORY_UNIFIED_BACK", "wc,coherent,cpu-only,unknown");
                // Thread counts tuned for 6 cores without SMT (3500X).
                // Note: VICTORY_TEXTURE_CATCHUP stays off on 16 GB RAM to avoid
                // large staging spikes / OOM.
                set("VICTORY_THIN_THREADS", "4");
                set("VICTORY_UNDER_THREADS", "2");
                set("VICTORY_WIDE_THREADS", "3");
                set("VICTORY_VIEW_THREADS", "2");
                set("VICTORY_LAND_THREADS", "2");
            }
            if self.reflection_estimate && !self.no_reflections {
                set("VICTORY_AMBIENT_SPECULAR", "1");
            }
            if !self.water_light {
                // water_shading:CS_TransmissionVolumetrics_Tiled and _Tiled_LocalLights.
                let base = FOXHOUND_FIXED.iter().find(|(k, _)| *k == "VICTORY_LEAVE_OUT").map_or("", |(_, v)| *v);
                set("VICTORY_LEAVE_OUT", &format!("{base},5dc3b25986622949,6f225b641c5b0708"));
            }
            if self.vram_limit_gb > 0 {
                set("VICTORY_VRAM_BUDGET_MB", &(self.vram_limit_gb * 1024).to_string());
            }
            match self.frame_rate {
                FrameRate::Title => {}
                FrameRate::Fps40 => set("VICTORY_FRAME_INTERVAL_MS", "25"),
                FrameRate::Fps60 => set("VICTORY_FRAME_INTERVAL_MS", "16.667"),
            }
            match self.rebar_windows {
                RebarWindows::Auto => {}
                RebarWindows::On => set("VICTORY_WINDOWS_BAR_MB", "3072"),
                RebarWindows::Off => set("VICTORY_WINDOWS_BAR_MB", "0"),
            }
            if self.card_cpu_heap {
                set("VICTORY_CARD_CPU_HEAP", "1");
            }
            if self.coalesce_kb > 0 {
                set("VICTORY_UM_COALESCE_KB", &self.coalesce_kb.to_string());
            }
            // 0.50 is the title's own scale: at or above it the patch changes nothing.
            if (0.05..0.5).contains(&self.lod_scale) {
                set("VICTORY_LOD_SCALE", &format!("{:.2}", self.lod_scale));
            }
            // 1.0 is the title's own threshold: at or under it the patch changes nothing.
            if self.small_cull > 1.0 && self.small_cull <= 16.0 {
                set("VICTORY_SMALL_CULL", &format!("{:.1}", self.small_cull));
            }
            if self.vehicle_lod_bias != 0.0 && (-2.0..=4.0).contains(&self.vehicle_lod_bias) {
                set("VICTORY_VEHICLE_LOD_BIAS", &format!("{:.2}", self.vehicle_lod_bias));
            }
            if !self.low_shadows.trim().is_empty() && self.low_shadows.trim() != "0" {
                set("VICTORY_LOW_SHADOWS", self.low_shadows.trim());
            }
            if self.low_volumetric {
                set("VICTORY_LOW_VOLUMETRIC", "1");
            }
            if self.show_hud {
                set("VICTORY_PANEL", "1");
            }
            if self.no_trees {
                set("VICTORY_NO_TREES", "1");
                set("VICTORY_TREE_QUALITY", "0");
                set("VICTORY_TREE_TESS", "0");
                set("VICTORY_FOLIAGE_TIER", "0");
                set("VICTORY_GRASS_SHADOWS", "0");
            }
            if self.no_cables {
                set("VICTORY_NO_CABLES", "1");
            }
            if self.draw_census {
                set("VICTORY_DRAW_CENSUS", "1");
            }
            if self.no_shadows {
                set("VICTORY_NO_SHADOWS", "1");
                set("VICTORY_LOW_SHADOWS", "512");
                set("VICTORY_SHADOW_CASCADES", "1");
                set("VICTORY_SHADOW_DIST", "0");
                set("VICTORY_SHADOW_EXTRAS", "0");
                set("VICTORY_GRASS_SHADOWS", "0");
            }
            if self.no_reflections {
                set("VICTORY_NO_REFLECTIONS", "1");
                set("VICTORY_MIRROR_AMBIENT", "0");
            }
            if self.ram16 {
                set("VICTORY_WINDOW_KB", "512");
                set("VICTORY_WINDOW_TAILS", "1");
                set("VICTORY_EARLY_TEXTURES_MS", "100");
            }
            if self.low_traffic {
                set("VICTORY_NO_HORIZON_TRAFFIC", "1");
                set("VICTORY_ITER_TIER", "0");
                set("VICTORY_TESS_LOW", "1");
                // +3.5 only when the vehicle LOD slider is left at the title's own:
                // a value chosen there wins (it was overridden before, 2026-12-03).
                if self.vehicle_lod_bias == 0.0 {
                    set("VICTORY_VEHICLE_LOD_BIAS", "3.50");
                }
            }
            let vd = self.vehicle_density.trim();
            if !vd.is_empty() && vd != "0" && !vd.eq_ignore_ascii_case("stock") {
                set("VICTORY_VEHICLE_DENSITY", vd);
            }
            let pd = self.ped_density.trim();
            if !pd.is_empty() && pd != "0" && !pd.eq_ignore_ascii_case("stock") {
                set("VICTORY_PED_DENSITY", pd);
            }
            if (1536..=3968).contains(&self.stream_pool_mb) {
                set("VICTORY_STREAM_POOL_MB", &self.stream_pool_mb.to_string());
            }
            if (0.10..1.0).contains(&self.world_dist_scale) {
                set("VICTORY_WORLD_DIST_SCALE", &format!("{:.2}", self.world_dist_scale));
            }
        }
        for item in self.extra_env.split([';', '\n']) {
            if let Some((k, v)) = item.trim().split_once('=')
                && !k.trim().is_empty()
            {
                let k = k.trim().to_string();
                e.retain(|(name, _)| *name != k);
                e.push((k, v.trim().to_string()));
            }
        }
        e
    }

    pub fn load(path: &Path) -> Settings {
        let mut s: Settings = std::fs::read_to_string(path)
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default();
        // The older FSR Frame Generation switch.
        if s.fsr_framegen {
            s.fsr_framegen = false;
            if s.framegen == FrameGen::Off {
                s.framegen = FrameGen::Fsr;
            }
        }
        // Legacy VIctory-NVIDIA layer selections fall back to our foxhound layer;
        // Leonida stays.
        s.layer = s.layer.current();
        // The old slider started at 1.0, the title's own threshold: switched on
        // but culling nothing. Those runs meant the balanced level.
        if (0.25..1.5).contains(&s.small_cull) {
            s.small_cull = 2.0;
        }
        // The old LOD slider ended at 0.50, the title's own scale: those runs
        // were stock, so they show as off now.
        if s.lod_scale >= 0.5 {
            s.lod_scale = 0.0;
        }
        s
    }


    /// The mode the run gets: on Series S the title's shipped FSR4 tables
    /// take only a 1280x720 scene of the 1920x1080 output ("maxRenderSize
    /// must be 1280x720 ... received 640x360", then the title ends itself;
    /// 2026-11-28), so every FidelityFX-path mode there is Quality.
    pub fn effective_mode(&self) -> UpscaleMode {
        if self.console == Console::SeriesS && self.upscaler != Upscaler::Dlss {
            UpscaleMode::Quality
        } else {
            self.upscale_mode
        }
    }
    /// Whether the title renders through its FidelityFX path (an FSR mode or
    /// FSR Frame Generation, foxhound layer).
    pub fn fidelityfx_path(&self) -> bool {
        // (DLSS too: on Series S the layer keeps the title's FSR4 context at the
        // sizes it accepts and DLSS upscales to the 1920x1080 output.)
        self.foxhound && (self.upscaler != Upscaler::Own || self.framegen == FrameGen::Fsr)
    }

    /// Writes foxhound's controls file from the mouse settings: the keys
    /// keep the layer's defaults (lines not given), the mouse turns the
    /// camera or not, at this sensitivity.
    pub fn write_controls(&self) -> std::io::Result<()> {
        let path = controls_file();
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        let mut text = format!(
            "mouse {}\nsensitivity {:.2}\ninvert_y {}\n",
            if self.mouse_look && self.keyboard { 1 } else { 0 },
            self.mouse_sens,
            if self.invert_y { 1 } else { 0 }
        );
        // Keyboard off: every function of the stand-in pad gets no keys
        // (mouse buttons are keys there too); only a real pad plays.
        if !self.keyboard {
            for name in PAD_FUNCTIONS {
                text.push_str(&format!("{name} 0 0\n"));
            }
        } else {
            // GTA 5/6 PC-style layout (F3 in-game toggles Driving WASD: W=gas, S=brake, Space=handbrake).
            text.push_str(
                "menu 1b 0\n\
                 view 56 0\n\
                 a 20 0d\n\
                 b 11 08\n\
                 x 52 0\n\
                 y 46 0\n\
                 up 26 0\n\
                 down 28 0\n\
                 left 25 0\n\
                 right 45 27\n\
                 lb 09 0\n\
                 rb 51 0\n\
                 ls 10 0\n\
                 rs 43 04\n\
                 lt 02 0\n\
                 rt 01 0\n\
                 move_up 57 0\n\
                 move_down 53 0\n\
                 move_left 41 0\n\
                 move_right 44 0\n",
            );
        }
        if std::fs::read_to_string(&path).ok().as_deref() != Some(text.as_str()) {
            std::fs::write(&path, text)?;
        }
        Ok(())
    }

    pub fn save(&self, path: &Path) -> std::io::Result<()> {
        let s = serde_json::to_string_pretty(self).map_err(std::io::Error::other)?;
        write_atomic(path, s.as_bytes())
    }

    /// Paths written on another PC (another user name, another drive) that
    /// are not here are found again: the game folder near the launcher, the
    /// cache under this user's local app data (made if missing), the
    /// emulator next to the launcher. Returns whether anything changed.
    pub fn fix_paths(&mut self, launcher_dir: &Path) -> bool {
        let mut changed = false;
        let has_game = |d: &Path| d.join("game_scarlett_master.exe").is_file();
        if self.game_dir.trim().is_empty() || !has_game(Path::new(self.game_dir.trim())) {
            if let Some(found) = find_game_dir(launcher_dir, has_game) {
                self.game_dir = found.display().to_string();
                changed = true;
            }
        }
        let cache = self.cache_dir.trim().to_string();
        let cache_ok = !cache.is_empty()
            && Path::new(&cache).parent().is_some_and(|p| p.exists())
            && std::fs::create_dir_all(&cache).is_ok();
        if !cache_ok {
            self.cache_dir = default_cache_dir();
            let _ = std::fs::create_dir_all(&self.cache_dir);
            changed = true;
        }
        if !self.emulator_path.trim().is_empty() && !Path::new(self.emulator_path.trim()).is_file() {
            self.emulator_path.clear();
            changed = true;
        }
        changed
    }
}

/// The folder holding `game_scarlett_master.exe` near the launcher: in a
/// folder above it, or one level inside one of those (a "Game" folder
/// first).
fn find_game_dir(launcher_dir: &Path, has_game: impl Fn(&Path) -> bool) -> Option<PathBuf> {
    for dir in launcher_dir.ancestors().take(5) {
        if has_game(dir) {
            return Some(dir.to_path_buf());
        }
        let game = dir.join("Game");
        if has_game(&game) {
            return Some(game);
        }
        let Ok(entries) = std::fs::read_dir(dir) else { continue };
        for entry in entries.flatten() {
            let p = entry.path();
            if p.is_dir() && has_game(&p) {
                return Some(p);
            }
        }
    }
    None
}

#[cfg(test)]
mod path_tests {
    use super::*;

    #[test]
    fn paths_of_another_pc_are_found_again() {
        let root = std::env::temp_dir().join(format!("vl-paths-{}", std::process::id()));
        let launcher = root.join("Launcher Claude Project");
        let game = root.join("Game");
        std::fs::create_dir_all(&launcher).unwrap();
        std::fs::create_dir_all(&game).unwrap();
        std::fs::write(game.join("game_scarlett_master.exe"), b"").unwrap();
        let mut s = Settings {
            game_dir: r"C:\Users\SomeoneElse\Desktop\Game".into(),
            cache_dir: r"Q:\Users\SomeoneElse\AppData\Local\VIctory\cache".into(),
            emulator_path: r"C:\Users\SomeoneElse\victory.exe".into(),
            ..Settings::default()
        };
        assert!(s.fix_paths(&launcher));
        assert_eq!(s.game_dir, game.display().to_string());
        assert_eq!(s.cache_dir, default_cache_dir());
        assert!(Path::new(&s.cache_dir).is_dir());
        assert!(s.emulator_path.is_empty());
        // Right already: nothing changes.
        assert!(!s.fix_paths(&launcher));
        let _ = std::fs::remove_dir_all(&root);
    }
}

#[cfg(test)]
mod foxhound_tests {
    use super::*;

    #[test]
    fn this_pc_on_foxhound_keeps_the_measured_choices() {
        let mut s = Settings::default();
        s.apply_profile(Profile::ThisPc, 6);
        s.mouse_look = true;
        let env = s.env();
        let get = |k: &str| env.iter().rev().find(|(n, _)| n == k).map(|(_, v)| v.clone());
        assert_eq!(get("VICTORY_SOFT_VIEWS").as_deref(), Some("copies"));
        assert_eq!(get("VICTORY_HEAP_SYNC_AT_SUBMIT").as_deref(), Some("1"));
        assert_eq!(get("VICTORY_THIN").as_deref(), Some("0"));
        assert_eq!(get("VICTORY_CARD_AWAKE"), None);
        assert_eq!(get("VICTORY_MOUSE"), None);
        assert!(get("VICTORY_CONTROLS_FILE").is_some());
        assert!(not_of_shaders("victory_log"));
        assert!(!not_of_shaders("VICTORY_SOFT_VIEWS"));
        // Without foxhound: as before.
        s.foxhound = false;
        let env = s.env();
        assert!(env.iter().all(|(k, _)| k != "VICTORY_SOFT_VIEWS"));
        assert!(env.iter().any(|(k, _)| k == "VICTORY_MOUSE"));
    }
}

#[cfg(test)]
mod upscale_tests {
    use super::*;

    fn get(e: &[(String, String)], k: &str) -> Option<String> {
        e.iter().rev().find(|(n, _)| n == k).map(|(_, v)| v.clone())
    }

    #[test]
    fn fsr_modes_take_the_fidelityfx_path_on_series_s() {
        let mut s = Settings::default();
        s.foxhound = true;
        s.console = Console::SeriesS;
        s.output = "1280x720".into();
        s.render_scale = 0.75;
        s.upscaler = Upscaler::Fsr;
        s.upscale_mode = UpscaleMode::Performance;
        let e = s.env();
        assert_eq!(get(&e, "VICTORY_FSR_PATH").as_deref(), Some("1"));
        // Series S: the title's FSR4 takes only Quality.
        assert_eq!(get(&e, "VICTORY_DLSS_MODE").as_deref(), Some("quality"));
        assert_eq!(get(&e, "VICTORY_OUTPUT").as_deref(), Some("1920x1080"));
        assert_eq!(get(&e, "VICTORY_UPSCALER"), None);
        assert_eq!(get(&e, "VICTORY_RENDER_SCALE"), None);
    }

    #[test]
    fn fsr_frame_generation_brings_its_line_and_mode() {
        let mut s = Settings::default();
        s.foxhound = true;
        s.thin = false;
        s.framegen = FrameGen::Fsr;
        s.upscale_mode = UpscaleMode::Balanced;
        s.frame_rate = FrameRate::Fps40;
        s.vram_limit_gb = 10;
        let e = s.env();
        assert_eq!(get(&e, "VICTORY_FRAMEGEN").as_deref(), Some("fsr"));
        assert_eq!(get(&e, "VICTORY_ASYNC_SUBMIT").as_deref(), Some("1"));
        assert_eq!(get(&e, "VICTORY_DLSS_MODE").as_deref(), Some(if s.console == Console::SeriesS { "quality" } else { "balanced" }));
        assert_eq!(get(&e, "VICTORY_FRAME_INTERVAL_MS").as_deref(), Some("25"));
        assert_eq!(get(&e, "VICTORY_VRAM_BUDGET_MB").as_deref(), Some("10240"));
    }

    #[test]
    fn own_upscaler_keeps_the_custom_output() {
        let mut s = Settings::default();
        s.foxhound = true;
        s.console = Console::SeriesS;
        s.output = "1280x720".into();
        s.render_scale = 0.75;
        let e = s.env();
        assert_eq!(get(&e, "VICTORY_UPSCALER").as_deref(), Some("6"));
        assert_eq!(get(&e, "VICTORY_FSR_PATH"), None);
        assert_eq!(get(&e, "VICTORY_FRAMEGEN"), None);
    }
}

#[cfg(test)]
mod series_x_modes {
    use super::*;

    #[test]
    fn series_x_keeps_the_chosen_mode() {
        let mut s = Settings::default();
        s.foxhound = true;
        s.console = Console::SeriesX;
        s.upscaler = Upscaler::Fsr;
        s.upscale_mode = UpscaleMode::Performance;
        let e = s.env();
        assert!(e.iter().any(|(k, v)| k == "VICTORY_DLSS_MODE" && v == "performance"));
    }
}

#[cfg(test)]
mod vram4_tests {
    use super::*;

    #[test]
    fn the_4_gb_profile_keeps_the_card_buffers_small() {
        let mut s = Settings::default();
        s.apply_profile(Profile::Vram4, 6);
        let e = s.env();
        let last = |k: &str| e.iter().rev().find(|(n, _)| n == k).map(|(_, v)| v.as_str());
        assert_eq!(last("VICTORY_CARD_BUFFERS_MB"), Some("256"));
        assert_eq!(last("VICTORY_CARD_BUFFERS_MIN_KB"), Some("4096"));
        assert_eq!(last("VICTORY_PORT_CONSTANTS"), Some("0"));
        assert_eq!(last("VICTORY_UPSCALER"), Some("6"));
        assert_eq!(last("VICTORY_CARD_AWAKE"), None);
    }
}

#[cfg(test)]
mod dlss_series_s_tests {
    use super::*;

    #[test]
    fn dlss_on_series_s_keeps_the_chosen_mode_and_the_1080p_output() {
        let mut s = Settings::default();
        s.foxhound = true;
        s.console = Console::SeriesS;
        s.output = "1280x720".into();
        s.render_scale = 0.75;
        s.upscaler = Upscaler::Dlss;
        s.upscale_mode = UpscaleMode::Performance;
        s.streamline_dir = r"C:\sl\bin\x64".into();
        let e = s.env();
        let last = |k: &str| e.iter().rev().find(|(n, _)| n == k).map(|(_, v)| v.as_str());
        assert_eq!(last("VICTORY_DLSS"), Some("1"));
        assert_eq!(last("VICTORY_DLSS_MODE"), Some("performance"));
        assert_eq!(last("VICTORY_OUTPUT"), Some("1920x1080"));
        assert_eq!(last("VICTORY_STREAMLINE_DIR"), Some(r"C:\sl\bin\x64"));
        assert_eq!(last("VICTORY_UPSCALER"), None);
        assert_eq!(last("VICTORY_RENDER_SCALE"), None);
    }
}


#[cfg(test)]
mod layer_tests {
    use super::*;

    #[test]
    fn foxhound_layer_keeps_its_framegen_and_perf_pack_avoids_catchup() {
        let mut s = Settings::default();
        s.foxhound = true;
        s.perf_pack = true;
        s.framegen = FrameGen::Fsr;
        let e = s.env();
        assert!(e.iter().any(|(k, v)| k == "VICTORY_FRAMEGEN" && v == "fsr"));
        assert!(e.iter().any(|(k, v)| k == "VICTORY_LAUNCHER_KEYS" && v == "1"));
        assert!(!e.iter().any(|(k, v)| k == "VICTORY_TEXTURE_CATCHUP" && v == "1"));
    }
}

/// A profile of the user's own: settings saved under a name (Profiller page),
/// kept in profiller.json beside the settings file. The game, layer and cache
/// paths are not part of it (loading keeps the current ones).
#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct SavedProfile {
    pub name: String,
    pub settings: Settings,
}

impl SavedProfile {
    pub fn new(name: &str, s: &Settings) -> SavedProfile {
        let mut settings = s.clone();
        settings.game_dir.clear();
        settings.emulator_path.clear();
        settings.cache_dir.clear();
        settings.active_saved.clear();
        SavedProfile { name: name.trim().to_string(), settings }
    }

    /// These settings with the current paths kept, marked as loaded from here.
    pub fn applied_to(&self, current: &Settings) -> Settings {
        let mut s = self.settings.clone();
        s.game_dir = current.game_dir.clone();
        s.emulator_path = current.emulator_path.clone();
        s.cache_dir = current.cache_dir.clone();
        s.profile = Profile::Custom;
        s.active_saved = self.name.clone();
        // Keep UI preferences intact when switching profiles.
        s.simple_mode = current.simple_mode;
        s.language = current.language;
        s.close_on_launch = current.close_on_launch;
        s.reopen_after_game = current.reopen_after_game;
        // Legacy VIctory-NVIDIA layer selections fall back to our foxhound layer;
        // Leonida stays, and its folder is the one set now when the profile has none.
        s.layer = s.layer.current();
        if s.leonida_dir.trim().is_empty() {
            s.leonida_dir = current.leonida_dir.clone();
        }
        s
    }
}

pub fn load_profiles(path: &Path) -> Vec<SavedProfile> {
    std::fs::read_to_string(path).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default()
}

pub fn save_profiles(path: &Path, profiles: &[SavedProfile]) -> std::io::Result<()> {
    let text = serde_json::to_string_pretty(profiles).map_err(std::io::Error::other)?;
    write_atomic(path, text.as_bytes())
}

impl Settings {
    /// A line about what these settings do, for a profile card.
    pub fn summary(&self) -> String {
        let console = match self.console {
            Console::SeriesS => "Series S",
            Console::SeriesX => "Series X",
        };
        let picture = if self.fidelityfx_path() && self.console == Console::SeriesS && self.upscaler == Upscaler::Dlss {
            // DLSS takes the title's upscale: the scene at the mode's share of 1920x1080.
            let k = self.effective_mode().scale();
            format!("DLSS {} · {:.0}x{:.0} → 1920x1080", self.effective_mode().title(), (1920.0 * k).round(), (1080.0 * k).round())
        } else if self.fidelityfx_path() && self.console == Console::SeriesS {
            "1920x1080 FSR4".to_string()
        } else if self.output.trim().is_empty() {
            "oyunun çözünürlüğü".to_string()
        } else if (0.5..=1.0).contains(&self.render_scale) {
            format!("{} · ölçek {:.2}", self.output.trim(), self.render_scale)
        } else {
            self.output.trim().to_string()
        };
        let upscaler = match self.upscaler {
            Upscaler::Own => "kendi büyütücüsü",
            Upscaler::Fsr => "FSR",
            Upscaler::Dlss => "DLSS",
        };
        let framegen = match self.framegen {
            FrameGen::Off => "kare üretimi yok",
            FrameGen::Fsr => "FSR kare üretimi",
            FrameGen::Dlss => "DLSS kare üretimi",
        };
        let layer = match self.layer {
            Layer::Ours => "bizim katman",
            Layer::Nvidia => "VIctory-NVIDIA",
            Layer::Both => "ikisi bir arada",
            Layer::Leonida => "Leonida (mandy)",
        };
        let mut line = format!("{console} · {picture} · {upscaler} · {framegen} · {layer} · doku {} MB/kare", self.texture_stage_mb);
        match self.rebar_windows {
            RebarWindows::Auto => {}
            RebarWindows::On => line.push_str(" · pencereler kartta"),
            RebarWindows::Off => line.push_str(" · pencereler RAM'de"),
        }
        if self.coalesce_kb > 0 {
            line.push_str(&format!(" · birleştirme {} KB", self.coalesce_kb));
        }
        if self.card_cpu_heap {
            line.push_str(" · kart kopyaları RAM'de");
        }
        line
    }
}

#[cfg(test)]
mod saved_profile_tests {
    use super::*;

    #[test]
    fn a_saved_profile_keeps_no_paths_and_loading_keeps_the_current_ones() {
        let mut s = Settings::default();
        s.game_dir = r"D:\oyun".into();
        s.texture_stage_mb = 192;
        let p = SavedProfile::new(" Gece ", &s);
        assert_eq!(p.name, "Gece");
        assert!(p.settings.game_dir.is_empty());
        let mut now = Settings::default();
        now.game_dir = r"E:\baska".into();
        let loaded = p.applied_to(&now);
        assert_eq!(loaded.game_dir, r"E:\baska");
        assert_eq!(loaded.texture_stage_mb, 192);
        assert_eq!(loaded.active_saved, "Gece");
    }
}

#[cfg(test)]
mod shared_memory_trials {
    use super::*;

    #[test]
    fn the_trials_reach_the_layer_only_when_chosen() {
        let mut s = Settings::default();
        s.foxhound = true;
        let has = |s: &Settings, k: &str| s.env().iter().any(|(n, _)| n == k);
        assert!(!has(&s, "VICTORY_WINDOWS_BAR_MB"));
        assert!(!has(&s, "VICTORY_UM_COALESCE_KB"));
        s.rebar_windows = RebarWindows::On;
        s.coalesce_kb = 16;
        s.card_cpu_heap = true;
        let e = s.env();
        assert!(e.iter().any(|(k, v)| k == "VICTORY_WINDOWS_BAR_MB" && v == "3072"));
        assert!(e.iter().any(|(k, v)| k == "VICTORY_UM_COALESCE_KB" && v == "16"));
        assert!(e.iter().any(|(k, v)| k == "VICTORY_CARD_CPU_HEAP" && v == "1"));
        s.rebar_windows = RebarWindows::Off;
        assert!(s.env().iter().any(|(k, v)| k == "VICTORY_WINDOWS_BAR_MB" && v == "0"));
    }
}

#[cfg(test)]
mod ui_preference_tests {
    use super::*;

    #[test]
    fn legacy_json_defaults_to_simple_mode_and_auto_language() {
        let s: Settings = serde_json::from_str("{}").unwrap();
        assert!(s.simple_mode);
        assert_eq!(s.language, Language::Auto);
        assert!(s.close_on_launch);
        assert!(s.reopen_after_game);
    }

    #[test]
    fn saved_profile_preserves_ui_preferences() {
        let mut s = Settings::default();
        s.texture_stage_mb = 192;
        s.simple_mode = false;
        s.language = Language::En;
        let saved = SavedProfile::new("Test", &s);

        let mut current = Settings::default();
        current.simple_mode = true;
        current.language = Language::De;

        let loaded = saved.applied_to(&current);
        assert!(loaded.simple_mode);
        assert_eq!(loaded.language, Language::De);
        assert_eq!(loaded.texture_stage_mb, 192);
    }

    #[test]
    fn hud_toggle_controls_victory_panel_without_retranslating_shaders() {
        let mut s = Settings::default();
        assert!(s.show_hud);
        assert!(not_of_shaders("VICTORY_PANEL"));
        assert!(s.env().iter().any(|(k, v)| k == "VICTORY_PANEL" && v == "1"));
        s.show_hud = false;
        assert!(!s.env().iter().any(|(k, _)| k == "VICTORY_PANEL"));
    }

    #[test]
    fn no_trees_emits_skip_env_without_retranslating_shaders() {
        let mut s = Settings::default();
        s.foxhound = true;
        s.no_trees = true;
        assert!(not_of_shaders("VICTORY_NO_TREES"));
        assert!(s.env().iter().any(|(k, v)| k == "VICTORY_NO_TREES" && v == "1"));
    }

    /// Leonida gets our content settings by its names, and none of foxhound's
    /// layer tuning; the switches follow the console, frame generation and DLSS.
    #[test]
    fn leonida_gets_content_settings_and_switches() {
        let mut s = Settings::default();
        s.foxhound = true;
        s.no_cables = true;
        s.no_trees = true;
        s.texture_guard = false;
        s.vehicle_density = "low".into();
        s.extra_env = "VICTORY_WORLD_DIST_SCALE=0.20; VICTORY_MIP_BIAS=1.5".into();
        let more = s.leonida_more();
        let has = |k: &str, v: &str| more.iter().any(|(n, x)| n == k && x == v);
        assert!(has("LEONIDA_NO_CABLES", "1") && has("LEONIDA_NO_TREES", "1"));
        assert!(has("LEONIDA_TEXTURE_GUARD", "0"));
        assert!(has("LEONIDA_WORLD_DIST_SCALE", "0.20"));
        // Our THIN choice wins over Leonida's script (on with six threads).
        assert!(has("LEONIDA_THIN", "0"));
        // The speed pack's 512 MB card windows in place of Leonida's 3 GB.
        let mut p = s.clone();
        p.perf_pack = true;
        assert!(p.leonida_more().iter().any(|(n, v)| n == "LEONIDA_WINDOWS_BAR_MB" && v == "512"));
        assert!(more.iter().all(|(n, _)| n.starts_with("LEONIDA_")));
        // foxhound's layer tuning and settings Leonida does not have stay out.
        assert!(!more.iter().any(|(n, _)| n == "LEONIDA_PIPELINE_WAIT_MS" || n == "LEONIDA_MIP_BIAS" || n == "LEONIDA_OUTPUT"));

        s.console = Console::SeriesS;
        s.display = Display::Fullscreen;
        s.framegen = FrameGen::Off;
        s.upscaler = Upscaler::Dlss;
        s.upscale_mode = UpscaleMode::UltraPerformance;
        assert_eq!(s.leonida_switches(), ("SeriesS,Fullscreen,NoFrameGen".into(), "ultra".into(), 0));
        s.framegen = FrameGen::Dlss;
        s.framegen_x = 9;
        s.upscaler = Upscaler::Own;
        s.display = Display::Windowed;
        assert_eq!(s.leonida_switches(), ("SeriesS".into(), String::new(), 6));
    }

    /// Loading the settings file and switching to a saved profile keep Leonida
    /// (they used to set every layer to `Ours`); the legacy layers become `Ours`.
    #[test]
    fn loading_and_profiles_keep_leonida() {
        let dir = std::env::temp_dir().join(format!("riptide-layer-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("victory-launcher.json");
        for (layer, want) in [(Layer::Leonida, Layer::Leonida), (Layer::Nvidia, Layer::Ours), (Layer::Ours, Layer::Ours)] {
            let mut s = Settings::default();
            s.layer = layer;
            s.leonida_dir = r"D:\mandy".into();
            std::fs::write(&file, serde_json::to_string(&s).unwrap()).unwrap();
            let loaded = Settings::load(&file);
            assert_eq!(loaded.layer, want, "{layer:?}");
            assert_eq!(loaded.leonida_dir, r"D:\mandy");
        }
        let _ = std::fs::remove_dir_all(&dir);
        let mut saved = Settings::default();
        saved.layer = Layer::Leonida;
        let profile = SavedProfile { name: "p".into(), settings: saved };
        let mut current = Settings::default();
        current.leonida_dir = r"E:\mandy".into();
        let applied = profile.applied_to(&current);
        assert_eq!((applied.layer, applied.leonida_dir.as_str()), (Layer::Leonida, r"E:\mandy"));
    }

    /// DLSS Frame Generation gets the Streamline folder whatever upscales
    /// (with FSR or the title's own it was left out, and frame generation off).
    #[test]
    fn dlss_frame_generation_gets_streamline_with_any_upscaler() {
        for upscaler in [Upscaler::Own, Upscaler::Fsr, Upscaler::Dlss] {
            let mut s = Settings::default();
            s.foxhound = true;
            s.framegen = FrameGen::Dlss;
            s.upscaler = upscaler;
            s.streamline_dir = r"C:\sl\bin\x64".into();
            let env = s.env();
            assert!(
                env.iter().any(|(k, v)| k == "VICTORY_STREAMLINE_DIR" && v == r"C:\sl\bin\x64"),
                "{upscaler:?}"
            );
        }
    }

    /// 1.0 is the title's own small-object threshold: sending it patches the
    /// title to what it already does, so only levels above it go out.
    #[test]
    fn small_cull_at_stock_threshold_is_not_sent() {
        let sent = |v: f32| {
            let mut s = Settings::default();
            s.foxhound = true;
            s.small_cull = v;
            s.env().into_iter().find(|(k, _)| k == "VICTORY_SMALL_CULL").map(|(_, v)| v)
        };
        assert_eq!(sent(0.0), None);
        assert_eq!(sent(1.0), None);
        assert_eq!(sent(2.0).as_deref(), Some("2.0"));
        assert_eq!(sent(4.5).as_deref(), Some("4.5"));
    }

    /// The start script is ASCII (Windows PowerShell 5.1 reads it as ANSI) and
    /// takes the launcher's `RIPTIDE_LEONIDA_*` as Leonida's `-More`.
    #[test]
    fn leonida_start_script_is_ascii_and_passes_more() {
        assert!(LEONIDA_START_SCRIPT.is_ascii());
        assert!(LEONIDA_START_SCRIPT.contains("Env:RIPTIDE_LEONIDA_*") && LEONIDA_START_SCRIPT.contains("More = $more"));
        assert_eq!("RIPTIDE_".len(), 8);
    }

    #[test]
    fn no_cables_and_draw_census_emit_env_without_retranslating_shaders() {
        let mut s = Settings::default();
        s.foxhound = true;
        assert!(!s.env().iter().any(|(k, _)| k == "VICTORY_NO_CABLES" || k == "VICTORY_DRAW_CENSUS"));
        s.no_cables = true;
        s.draw_census = true;
        assert!(not_of_shaders("VICTORY_NO_CABLES") && not_of_shaders("VICTORY_DRAW_CENSUS"));
        assert!(s.env().iter().any(|(k, v)| k == "VICTORY_NO_CABLES" && v == "1"));
        assert!(s.env().iter().any(|(k, v)| k == "VICTORY_DRAW_CENSUS" && v == "1"));
    }

    #[test]
    fn no_shadows_no_reflections_and_low_traffic_emit_expected_env_without_retranslating_shaders() {
        let mut s = Settings::default();
        s.foxhound = true;
        s.reflection_estimate = true;
        s.no_shadows = true;
        s.no_reflections = true;
        s.low_traffic = true;
        s.vehicle_density = "low".into();
        s.ped_density = "med".into();
        s.stream_pool_mb = 2048;
        s.world_dist_scale = 0.50;
        s.vehicle_lod_bias = 1.0;
        let env = s.env();
        let has = |key: &str, val: &str| env.iter().any(|(k, v)| k == key && v == val);
        assert!(has("VICTORY_NO_SHADOWS", "1"));
        assert!(has("VICTORY_LOW_SHADOWS", "512"));
        assert!(has("VICTORY_SHADOW_CASCADES", "1"));
        assert!(has("VICTORY_SHADOW_DIST", "0"));
        assert!(has("VICTORY_SHADOW_EXTRAS", "0"));
        assert!(has("VICTORY_GRASS_SHADOWS", "0"));
        assert!(has("VICTORY_NO_REFLECTIONS", "1"));
        assert!(has("VICTORY_MIRROR_AMBIENT", "0"));
        assert!(!env.iter().any(|(k, _)| k == "VICTORY_AMBIENT_SPECULAR"));
        assert!(has("VICTORY_NO_HORIZON_TRAFFIC", "1"));
        assert!(has("VICTORY_ITER_TIER", "0"));
        assert!(has("VICTORY_TESS_LOW", "1"));
        // The slider's own value wins over the traffic switch's +3.5 ...
        assert!(has("VICTORY_VEHICLE_LOD_BIAS", "1.00"));
        assert!(!has("VICTORY_VEHICLE_LOD_BIAS", "3.50"));
        // ... which applies only with the slider at the title's own.
        let mut t = s.clone();
        t.vehicle_lod_bias = 0.0;
        assert!(t.env().iter().any(|(k, v)| k == "VICTORY_VEHICLE_LOD_BIAS" && v == "3.50"));
        assert!(has("VICTORY_VEHICLE_DENSITY", "low"));
        assert!(has("VICTORY_PED_DENSITY", "med"));
        assert!(has("VICTORY_STREAM_POOL_MB", "2048"));
        assert!(has("VICTORY_WORLD_DIST_SCALE", "0.50"));
        for k in [
            "VICTORY_NO_SHADOWS",
            "VICTORY_LOW_SHADOWS",
            "VICTORY_SHADOW_CASCADES",
            "VICTORY_SHADOW_DIST",
            "VICTORY_SHADOW_EXTRAS",
            "VICTORY_GRASS_SHADOWS",
            "VICTORY_NO_REFLECTIONS",
            "VICTORY_MIRROR_AMBIENT",
            "VICTORY_NO_HORIZON_TRAFFIC",
            "VICTORY_ITER_TIER",
            "VICTORY_TESS_LOW",
            "VICTORY_VEHICLE_DENSITY",
            "VICTORY_PED_DENSITY",
            "VICTORY_STREAM_POOL_MB",
            "VICTORY_WORLD_DIST_SCALE",
        ] {
            assert!(not_of_shaders(k), "{k} must stay in NOT_OF_SHADERS");
        }
    }
}

