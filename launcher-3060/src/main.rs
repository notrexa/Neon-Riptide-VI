#![windows_subsystem = "windows"]

mod hw;
mod i18n;
mod news;
mod runner;
mod settings;

use eframe::egui::{
    self, Align, Color32, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Layout,
    Margin, RichText, Stroke, Vec2,
};
use hw::Hardware;
use i18n::{Language, Strings};
use runner::{Line, Stream, Task};
use settings::{Console, Display, FrameGen, FrameRate, Layer, Profile, RebarWindows, SavedProfile, Settings, UpscaleMode, Upscaler};
use std::os::windows::process::CommandExt;
use std::collections::VecDeque;
use std::path::{Path, PathBuf};
use std::process::Child;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex};

// ---- design tokens: GTA VI's dusk (VILauncher's layout): a deep violet
// night, and the VI logo's sunset (gold → orange → pink → violet) for what
// matters ----------------------------------------------------------------
const BG: Color32 = Color32::from_rgb(0x0C, 0x0C, 0x10);
/// The sidebar.
const PANEL: Color32 = Color32::from_rgb(0x06, 0x06, 0x08);
/// The home page's ground (the wordmark is see-through, the art fades into it).
const HERO_BG: Color32 = BG;
const CARD: Color32 = Color32::from_rgb(0x15, 0x15, 0x1A);
const CARD_HI: Color32 = Color32::from_rgb(0x1F, 0x1F, 0x25);
const BORDER: Color32 = Color32::from_rgb(0x2A, 0x2A, 0x31);
const TEXT: Color32 = Color32::from_rgb(0xFA, 0xFA, 0xFA);
const MUTED: Color32 = Color32::from_rgb(0xA1, 0xA1, 0xAA);
/// Group labels and the quietest text.
const FAINT: Color32 = Color32::from_rgb(0x71, 0x71, 0x7A);
/// GTA VI pink: what is on, the middle of the main action's sunset.
const ACCENT: Color32 = Color32::from_rgb(0xE9, 0x40, 0x8F);
const ACCENT_DIM: Color32 = Color32::from_rgb(0x3B, 0x12, 0x29);
const ON_ACCENT: Color32 = Color32::WHITE;
/// Accent text on dark (information, live settings): sunset peach.
const CYAN: Color32 = Color32::from_rgb(0xF0, 0x8C, 0xC0);
/// Sunset orange: the gradients' warm end; settings that wait for a restart.
const SUNSET: Color32 = Color32::from_rgb(0xFF, 0x8A, 0x3D);
/// The VI logo's top (gold) and bottom (violet).
const GOLD: Color32 = Color32::from_rgb(0xFF, 0xC2, 0x5C);
const VIOLET: Color32 = Color32::from_rgb(0x9A, 0x4D, 0xE0);
const GOOD: Color32 = Color32::from_rgb(0x4A, 0xDE, 0x80);
const WARN: Color32 = Color32::from_rgb(0xFF, 0xB8, 0x4D);
const ERR: Color32 = Color32::from_rgb(0xFF, 0x55, 0x6B);
/// A row under the pointer, and the edge of a raised control.
const HOVER: Color32 = Color32::from_rgb(0x14, 0x14, 0x19);
const EDGE: Color32 = Color32::from_rgb(0x3A, 0x3A, 0x43);
/// The corners of buttons, rows and fields (cards take a little more).
const R: u8 = 10;
/// Headings in Segoe UI Semibold, large titles and the nav in Segoe UI Bold,
/// the wordmark's script word in Segoe Script (each falls back to the text face).
const HEAD: &str = "head";
const DISPLAY: &str = "display";
const SCRIPT: &str = "script";
/// The page's top row (the page links at its right).
const TOP_BAR: f32 = 80.0;
/// The sidebar's width.
const SIDEBAR: f32 = 264.0;

const LOG_MAX: usize = 5000;

/// The launcher window's title: also how Windows calls find it (F1 menu).
const APP_TITLE: &str = "VI Riptide";
const APP_VERSION: &str = "4.7.1";
const APP_BUILD: &str = env!("RIPTIDE_BUILD");

#[derive(PartialEq, Clone, Copy)]
enum Tab {
    Home,
    Profiles,
    Graphics,
    Performance,
    Controls,
    New,
    Log,
}

impl Tab {
    const ALL: [Tab; 7] = [Tab::Home, Tab::Profiles, Tab::Graphics, Tab::Performance, Tab::Controls, Tab::New, Tab::Log];
    const SIMPLE: [Tab; 3] = [Tab::Home, Tab::Graphics, Tab::Controls];
    /// The sections of the settings page (sidebar), advanced and simple.
    const SETTINGS: [Tab; 5] = [Tab::Profiles, Tab::Graphics, Tab::Performance, Tab::Controls, Tab::New];
    const SETTINGS_SIMPLE: [Tab; 2] = [Tab::Graphics, Tab::Controls];

    /// The top row's page this tab is on.
    fn page(self) -> Page {
        match self {
            Tab::Home => Page::Home,
            Tab::Log => Page::Log,
            _ => Page::Settings,
        }
    }

    fn label(self, t: &Strings) -> &'static str {
        match self {
            Tab::Home => t.tab_home,
            Tab::Profiles => t.tab_profiles,
            Tab::Graphics => t.tab_graphics,
            Tab::Performance => t.tab_performance,
            Tab::Controls => t.tab_controls,
            Tab::New => t.tab_new,
            Tab::Log => t.tab_log,
        }
    }

    fn blurb(self, t: &Strings) -> &'static str {
        match self {
            Tab::Home => t.tab_home_blurb,
            Tab::Profiles => t.tab_profiles_blurb,
            Tab::Graphics => t.tab_graphics_blurb,
            Tab::Performance => t.tab_performance_blurb,
            Tab::Controls => t.tab_controls_blurb,
            Tab::New => t.tab_new_blurb,
            Tab::Log => t.tab_log_blurb,
        }
    }
}

/// The pages of the top row; the settings page's sections are in the sidebar.
#[derive(PartialEq, Clone, Copy)]
enum Page {
    Home,
    Settings,
    Log,
}

/// "Settings" in the interface's language (the top row's link).
fn settings_word(lang: Language) -> &'static str {
    match lang.resolve() {
        Language::Tr => "Ayarlar",
        Language::Es => "Ajustes",
        Language::Pt => "Configurações",
        Language::De => "Einstellungen",
        Language::Fr => "Paramètres",
        Language::It => "Impostazioni",
        Language::Pl => "Ustawienia",
        Language::Ru => "Настройки",
        Language::Zh => "设置",
        Language::Ja => "設定",
        _ => "Settings",
    }
}

fn task_label(task: Task, t: &Strings) -> &'static str {
    match task {
        Task::Play => t.task_play,
        Task::Shaders => t.task_shaders,
        Task::Warm => t.task_warm,
    }
}

fn mode_title(m: UpscaleMode, t: &Strings) -> &'static str {
    match m {
        UpscaleMode::Native => t.mode_native,
        UpscaleMode::Quality => t.mode_quality,
        UpscaleMode::Balanced => t.mode_balanced,
        UpscaleMode::Performance => t.mode_perf,
        UpscaleMode::UltraPerformance => t.mode_ultra,
    }
}

fn profile_title(p: Profile, t: &Strings) -> &'static str {
    match p {
        Profile::Antigravity => t.profile_antigravity,
        Profile::ThisPc => t.profile_this_pc,
        Profile::Rtx4060 => t.profile_rtx4060,
        Profile::Vram4 => t.profile_vram4,
        Profile::Pareto => t.profile_pareto,
        Profile::Custom => t.profile_custom,
    }
}

struct Running {
    task: Task,
    child: Child,
    started: std::time::Instant,
}

struct App {
    s: Settings,
    /// The logo and the backdrop are loaded (once).
    art_loaded: bool,
    /// The project's updates from GitHub (home page).
    news: news::Shared,
    saved: Settings,
    settings_path: PathBuf,
    launcher_dir: PathBuf,
    hw: Arc<Mutex<Option<Hardware>>>,
    tab: Tab,
    log: VecDeque<Line>,
    tx: Sender<Line>,
    rx: Receiver<Line>,
    running: Option<Running>,
    logfile: Option<std::fs::File>,
    status: String,
    /// What runs after the current task ends well (Play: shaders, pipelines,
    /// then the title).
    queue: VecDeque<Task>,
    /// The stamp written once the shaders' translation ends well.
    shader_stamp: Option<String>,
    /// The in-game menu (F1 in the game's window, or the button) is shown.
    menu_open: bool,
    /// The settings the running game started with: what the menu's
    /// "after a restart" settings are compared with.
    at_launch: Option<Settings>,
    /// The game was stopped to start again with new settings.
    restart: bool,
    /// Frames the in-game menu has been shown (it takes the front at first).
    menu_frames: u32,
    /// The user's saved profiles (profiller.json), the name typed to save one,
    /// and the one whose delete waits for a second click.
    profiles: Vec<SavedProfile>,
    profile_name: String,
    confirm_delete: Option<usize>,
    cjk_fonts_loaded: bool,
    /// The settings section the top row's "Settings" opens.
    last_settings: Tab,
    /// The see-through wordmark (home page).
    logo: Option<egui::TextureHandle>,
    /// The home page's art (a beach at dusk).
    backdrop: Option<egui::TextureHandle>,
    /// The page last shown and when it came (its content fades and slides in).
    tab_shown: Tab,
    tab_since: f64,
    /// What the sidebar's search box holds (profiles whose name has it are listed).
    profile_filter: String,
}

/// `--reopen-after <pid>`: this copy has no window; it waits for the game,
/// then opens the launcher again.
const REOPEN_AFTER: &str = "--reopen-after";
/// `--game-exited <code>`: the launcher was opened again after the game ended
/// with that code.
const GAME_EXITED: &str = "--game-exited";

/// The value after `flag` on the command line.
fn arg_after(flag: &str) -> Option<String> {
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        if a == flag {
            return args.next();
        }
    }
    None
}

fn main() -> eframe::Result {
    if let Some(pid) = arg_after(REOPEN_AFTER).and_then(|p| p.parse::<u32>().ok()) {
        reopen_after(pid);
        return Ok(());
    }
    let mut viewport = egui::ViewportBuilder::default();
    if let Ok(icon) = eframe::icon_data::from_png_bytes(include_bytes!("../assets/icon-256.png")) {
        viewport = viewport.with_icon(icon);
    }
    let options = eframe::NativeOptions {
        viewport: viewport
            .with_title(APP_TITLE)
            .with_inner_size([1200.0, 800.0])
            .with_min_inner_size([980.0, 640.0]),
        ..Default::default()
    };
    eframe::run_native(
        APP_TITLE,
        options,
        Box::new(|cc| Ok(Box::new(App::new(cc)))),
    )
}

impl App {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let launcher_dir = std::env::current_exe()
            .ok()
            .and_then(|p| p.parent().map(|p| p.to_path_buf()))
            .unwrap_or_else(|| PathBuf::from("."));
        // One settings file for every copy of the launcher: the release copy in
        // the project folder and a build run from target\release share the
        // file of the folder that holds the emulator.
        let settings_path = launcher_dir
            .ancestors()
            .take(5)
            .find(|d| {
                d.join("victory.exe").exists() || d.join("victory-3d-rtx-pareto-residency.exe").exists()
            })
            .unwrap_or(&launcher_dir)
            .join("victory-launcher.json");
        let mut s = Settings::load(&settings_path);
        // Paths of another PC (another user name or drive) are found again here.
        if s.fix_paths(&launcher_dir) {
            let _ = s.save(&settings_path);
        }
        let cjk = s.language.is_cjk();
        setup_style(&cc.egui_ctx, cjk);
        let t = i18n::strings(s.language);
        let init_tab = std::env::var("VICTORY_LAUNCHER_TAB")
            .ok()
            .and_then(|v| v.parse::<usize>().ok())
            .and_then(|i| Tab::ALL.get(i).copied())
            .filter(|tab| !s.simple_mode || Tab::SIMPLE.contains(tab))
            .unwrap_or(Tab::Home);

        let hw = Arc::new(Mutex::new(None));
        {
            let hw = hw.clone();
            let ctx = cc.egui_ctx.clone();
            std::thread::spawn(move || {
                let d = hw::detect();
                *hw.lock().unwrap() = Some(d);
                ctx.request_repaint();
            });
        }
        let profiles = settings::load_profiles(&settings_path.with_file_name("profiller.json"));
        // A look for a design review (VICTORY_LAUNCHER_SHOT) writes nothing of
        // the user's: its saves go to a scratch file.
        let settings_path = if std::env::var_os("VICTORY_LAUNCHER_SHOT").is_some() {
            std::env::temp_dir().join("vl-review").join("victory-launcher.json")
        } else {
            settings_path
        };
        let (tx, rx) = channel();
        // (VICTORY_LAUNCHER_MENU_PREVIEW=<seconds>: an F1 line as the game sends one, that
        // late, to see the menu come up over a minimized launcher.)
        if let Some(secs) = std::env::var("VICTORY_LAUNCHER_MENU_PREVIEW").ok().and_then(|v| v.parse::<u64>().ok()).filter(|&s| s > 1) {
            let tx = tx.clone();
            let ctx = cc.egui_ctx.clone();
            std::thread::spawn(move || {
                std::thread::sleep(std::time::Duration::from_secs(secs));
                f1_arrived();
                let _ = tx.send(Line { stream: Stream::Out, text: "victory-key F1".into() });
                ctx.request_repaint();
            });
        }
        let news_shared: news::Shared = Default::default();
        {
            let ctx = cc.egui_ctx.clone();
            news::fetch(news_shared.clone(), move || ctx.request_repaint());
        }
        let mut app = App {
            saved: s.clone(),
            art_loaded: false,
            news: news_shared,
            s,
            settings_path,
            launcher_dir,
            hw,
            // (VICTORY_LAUNCHER_TAB=<n>: open on page n, to look at it.)
            tab: init_tab,
            log: VecDeque::new(),
            tx,
            rx,
            running: None,
            logfile: None,
            queue: VecDeque::new(),
            shader_stamp: None,
            // (VICTORY_LAUNCHER_MENU_PREVIEW=1: the in-game menu at once, to look at it.)
            menu_open: std::env::var("VICTORY_LAUNCHER_MENU_PREVIEW").is_ok_and(|v| v == "1"),
            at_launch: None,
            restart: false,
            menu_frames: 0,
            profiles,
            profile_name: String::new(),
            confirm_delete: None,
            status: t.ready.into(),
            cjk_fonts_loaded: cjk,
            last_settings: Tab::Graphics,
            logo: None,
            backdrop: None,
            tab_shown: init_tab,
            tab_since: 0.0,
            profile_filter: String::new(),
        };
        app.report_game_exit();
        app
    }

    /// Opened again after the game ended (`--game-exited <code>`): how it ended.
    fn report_game_exit(&mut self) {
        let Some(code) = arg_after(GAME_EXITED).and_then(|c| c.parse::<u32>().ok()) else { return };
        let t = i18n::strings(self.s.language);
        let msg = if code == 0 {
            format!("✔ {} kapandı", t.task_play)
        } else {
            format!("✖ {}: 0x{code:08X}{}", t.task_play, exit_reason(code))
        };
        self.status = msg.clone();
        self.push(Stream::Launcher, msg);
    }

    fn sync_fonts(&mut self, ctx: &egui::Context) {
        if self.s.language.is_cjk() && !self.cjk_fonts_loaded {
            apply_fonts(ctx, true);
            self.cjk_fonts_loaded = true;
        }
    }

    fn threads(&self) -> u32 {
        self.hw
            .lock()
            .unwrap()
            .as_ref()
            .map(|h| h.threads)
            .filter(|&t| t > 0)
            .unwrap_or(6)
    }

    fn push(&mut self, stream: Stream, text: impl Into<String>) {
        self.add_line(Line {
            stream,
            text: text.into(),
        });
    }

    fn add_line(&mut self, l: Line) {
        if let Some(f) = self.logfile.as_mut() {
            use std::io::Write;
            let _ = writeln!(f, "{}", l.text);
        }
        self.log.push_back(l);
        while self.log.len() > LOG_MAX {
            self.log.pop_front();
        }
    }

    fn problems(&self) -> Vec<String> {
        let t = i18n::strings(self.s.language);
        let mut p = Vec::new();
        if self.s.layer == Layer::Leonida {
            match self.s.leonida_dir(&self.base_dir()) {
                Some(dir) if dir.join("scripts").join("play-d3d12.ps1").is_file() => {}
                Some(dir) => p.push(format!("Leonida (mandy) klasöründe scripts\\play-d3d12.ps1 yok: {}", dir.display())),
                None => p.push("Leonida (mandy) klasörü bulunamadı: launcher'ın yanına ya da üstüne 'mandy' olarak koy veya yolunu yaz".into()),
            }
        } else {
            let emu = self.s.emulator(&self.launcher_dir);
            if !emu.exists() {
                p.push(format!("{}: {}", t.prob_no_victory, emu.display()));
            }
        }
        if self.s.game_dir.trim().is_empty() {
            p.push(t.prob_no_game_dir.into());
        } else if !self.s.game_exe().exists() {
            p.push(t.prob_no_game_exe.into());
        }
        p
    }

    /// The stamp of a translation: the layer's size and time, the game folder
    /// and every switch that changes a shader (foxhound's launcher does the
    /// same). Another stamp than the last: the shaders are translated again.
    fn stamp(&self) -> String {
        let emu = self.s.emulator(&self.launcher_dir);
        let (len, time) = std::fs::metadata(&emu)
            .map(|m| (m.len(), m.modified().ok().and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map_or(0, |d| d.as_secs())))
            .unwrap_or((0, 0));
        let mut parts: Vec<String> = self
            .s
            .env()
            .into_iter()
            .filter(|(k, _)| !settings::not_of_shaders(k))
            .map(|(k, v)| format!("{k}={v}"))
            .collect();
        parts.sort();
        parts.dedup();
        format!("{len} {time} {} {}", self.s.game_dir.trim(), parts.join(" "))
    }

    /// The folder of the settings file (the one holding victory.exe): the run's
    /// logs and the shaders' stamp go there, also when the launcher itself
    /// sits in a folder below it (Launcher, away from DLL mods beside the
    /// game's layer).
    fn base_dir(&self) -> PathBuf {
        self.settings_path.parent().map_or_else(|| self.launcher_dir.clone(), |p| p.to_path_buf())
    }

    fn stamp_path(&self) -> PathBuf {
        self.base_dir().join("hazirlik.txt")
    }

    /// Play: with foxhound, the shaders are translated when the layer or a
    /// switch changed, the pipelines earlier runs asked for are compiled,
    /// then the title starts. Without it, the title starts at once.
    fn play(&mut self, ctx: &egui::Context) {
        if self.running.is_some() {
            return;
        }
        // Play starts the game at once, unless the layer or a switch that
        // shaders depend on changed since the last translation: then the
        // shaders the earlier runs met are translated first (once), or the
        // game would translate thousands of them while playing and stutter.
        // Pipelines are not warmed here ("Pipeline'ları ısıt" still does).
        self.queue.clear();
        self.shader_stamp = None;
        let stamp = self.stamp();
        let done = std::fs::read_to_string(self.stamp_path()).unwrap_or_default();
        // (Leonida's own script translates and warms before it starts.)
        if self.s.foxhound && self.s.layer != Layer::Leonida && done.trim() != stamp.trim() {
            self.push(
                Stream::Launcher,
                "⟳ Katman ya da ayar değişti: takılma olmasın diye shader'lar önce bir kez çevriliyor, sonra oyun açılacak.".to_string(),
            );
            self.shader_stamp = Some(stamp);
            self.queue.push_back(Task::Play);
            self.start(Task::Shaders, ctx);
        } else {
            self.start(Task::Play, ctx);
        }
    }

    fn start(&mut self, task: Task, ctx: &egui::Context) {
        if self.running.is_some() {
            return;
        }
        let problems = self.problems();
        let t = i18n::strings(self.s.language);
        // Shaders/warm only need the emulator and the game dir too.
        if !problems.is_empty() {
            for p in problems {
                self.push(Stream::Launcher, format!("✖ {p}"));
            }
            if !self.s.simple_mode {
                self.tab = Tab::Log;
            }
            self.status = t.start_failed.into();
            return;
        }
        if self.s != self.saved {
            let _ = self.s.save(&self.settings_path);
            self.saved = self.s.clone();
        }
        if self.s.layer == Layer::Leonida {
            if task != Task::Play {
                self.push(
                    Stream::Launcher,
                    "Leonida gölgelendiricilerini ve pipeline'larını Oyna'da kendisi hazırlar; bu düğme yalnızca VIctory katmanı için.",
                );
                return;
            }
            self.start_leonida(ctx);
            return;
        }
        let emu = self.s.emulator(&self.launcher_dir);
        let mut args: Vec<String> = Vec::new();
        match task {
            Task::Play => {
                args.push("run".into());
                args.push(self.s.game_exe().display().to_string());
                args.push("--console".into());
                args.push(self.s.console.arg().into());
                args.push("--execute".into());
            }
            Task::Shaders => {
                args.push("shaders".into());
                if self.s.shader_jobs > 0 {
                    args.push("--jobs".into());
                    args.push(self.s.shader_jobs.to_string());
                }
                args.push(self.s.game_dir.trim().to_string());
            }
            Task::Warm => {
                args.push("warm".into());
                if self.s.warm_jobs > 0 {
                    args.push("--jobs".into());
                    args.push(self.s.warm_jobs.to_string());
                }
            }
        }
        let mut env = self.s.env();
        // Frame generation mods kept as plain DLLs beside the layer (not as winmm.dll,
        // which Windows would load into this launcher too and break its window): the
        // game loads them itself (VICTORY_PRELOAD_DLLS).
        if task == Task::Play
            && let Some(dir) = emu.parent()
        {
            // OptiScaler / DLSS Enabler sit beside the layer as winhttp.dll: a name
            // they accept (DLSS Enabler refuses any other than psapi, version,
            // winhttp, winmm, dbghelp, dxgi) that the layer imports, so Windows
            // loads them into the game at its start, and this launcher never
            // loads (as version.dll it closed the launcher when the F1 menu
            // opened, 2026-11-30). MFG Unlocker, under its own name, is loaded
            // by the layer.
            let found = |n: &str| Some(dir.join(n)).filter(|p| p.is_file()).map(|p| p.display().to_string());
            if found("MFGUnlocker.dll").is_some() && found("winhttp.dll").is_some() {
                self.push(
                    Stream::Launcher,
                    "⚠ MFGUnlocker.dll ile winhttp.dll (DLSS Enabler) birlikte açık: açılışta 0xC0000409 çökmesine yol açar; birinin adını .kapali yap.",
                );
            }
            let mods: Vec<String> = ["winhttp.dll", "MFGUnlocker.dll"].iter().filter_map(|n| found(n)).collect();
            if !mods.is_empty() {
                env.push(("VICTORY_PRELOAD_DLLS".into(), mods.join(";")));
            }
            for wrong in ["OptiScaler.dll", "version.dll", "winmm.dll", "dxgi.dll"] {
                if dir.join(wrong).is_file() {
                    self.push(Stream::Launcher, format!("⚠ {wrong}: bu adla mod oyuna yüklenmez ya da launcher'ı bozar; OptiScaler / DLSS Enabler için adını winhttp.dll yap."));
                }
            }
        }
        if self.s.foxhound {
            // The tools cannot ask the card as a run does: NVIDIA cards run
            // waves of 32 lanes (as foxhound's launcher tells them).
            if task != Task::Play {
                env.push(("VICTORY_HOST_WAVE".into(), "32".into()));
            }
            let _ = self.s.write_controls();
        }
        // Every run writes its full output next to the launcher; the run
        // before is kept as onceki-calistirma.log.
        // Shader and pipeline preparation keeps its own log, so it never pushes
        // the last game's log out of onceki-calistirma.log.
        if task == Task::Play {
            let log = self.base_dir().join("son-calistirma.log");
            let _ = std::fs::rename(&log, self.base_dir().join("onceki-calistirma.log"));
            self.logfile = std::fs::File::create(log).ok();
        } else {
            self.logfile = std::fs::File::create(self.base_dir().join("hazirlik-calistirma.log")).ok();
        }
        let t = i18n::strings(self.s.language);
        self.push(Stream::Launcher, "────────────────────────────────────────");
        self.push(
            Stream::Launcher,
            format!("▶ {} başlıyor: {} {}", task_label(task, t), emu.display(), args.join(" ")),
        );
        for (k, v) in &env {
            self.push(Stream::Launcher, format!("  {k}={v}"));
        }
        if task == Task::Play && self.s.close_on_launch {
            if let Some(f) = self.logfile.as_mut() {
                use std::io::Write;
                let _ = f.flush();
            }
            let file = self.logfile.take();
            match runner::spawn_detached(&emu, &args, &env, file) {
                Ok(child) => {
                    set_priority(&child, &self.s);
                    if self.s.reopen_after_game {
                        // A windowless copy of the launcher waits for the game.
                        if let Ok(me) = std::env::current_exe() {
                            let _ = std::process::Command::new(me)
                                .args([REOPEN_AFTER, &child.id().to_string()])
                                .current_dir(&self.launcher_dir)
                                .spawn();
                        }
                    }
                    let _ = self.s.save(&self.settings_path);
                    self.saved = self.s.clone();
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                }
                Err(e) => {
                    self.push(Stream::Launcher, format!("✖ {}: {e}", t.start_failed));
                    self.status = t.start_failed.into();
                    if !self.s.simple_mode {
                        self.tab = Tab::Log;
                    }
                }
            }
            return;
        }
        let c = ctx.clone();
        // At most ten repaints a second however fast lines come.
        match runner::spawn(&emu, &args, &env, self.tx.clone(), move || {
            c.request_repaint_after(std::time::Duration::from_millis(100))
        }) {
            Ok(child) => {
                self.running = Some(Running {
                    task,
                    child,
                    started: std::time::Instant::now(),
                });
                self.status = format!("{} {}", task_label(task, t), t.running_suffix);
                if task == Task::Play {
                    self.at_launch = Some(self.s.clone());
                }
                if task != Task::Play && !self.s.simple_mode {
                    self.tab = Tab::Log;
                }
            }
            Err(e) => {
                self.push(Stream::Launcher, format!("✖ {}: {e}", t.start_failed));
                self.status = t.start_failed.into();
                if !self.s.simple_mode {
                    self.tab = Tab::Log;
                }
            }
        }
    }

    /// Play on Leonida: its own `scripts\play-d3d12.ps1` through our start
    /// script ([`settings::LEONIDA_START_SCRIPT`]), our content settings as its
    /// `-More` (given as `RIPTIDE_LEONIDA_*`), the console, frame generation,
    /// window and DLSS as its switches. Its output comes here as VIctory's does.
    fn start_leonida(&mut self, ctx: &egui::Context) {
        let t = i18n::strings(self.s.language);
        let Some(mandy) = self.s.leonida_dir(&self.base_dir()) else {
            return;
        };
        let script = self.base_dir().join("leonida-baslat.ps1");
        if let Err(e) = std::fs::write(&script, settings::LEONIDA_START_SCRIPT) {
            self.push(Stream::Launcher, format!("✖ {}: {}: {e}", t.start_failed, script.display()));
            return;
        }
        let (switches, dlss, frame_gen) = self.s.leonida_switches();
        let mut args: Vec<String> = ["-NoProfile", "-ExecutionPolicy", "Bypass", "-File"].map(String::from).to_vec();
        args.push(script.display().to_string());
        args.extend(["-Mandy".to_string(), mandy.display().to_string(), "-Game".to_string(), self.s.game_dir.trim().to_string()]);
        if !switches.is_empty() {
            args.extend(["-Switches".to_string(), switches]);
        }
        if !dlss.is_empty() {
            args.extend(["-Dlss".to_string(), dlss]);
        }
        if frame_gen > 0 {
            args.extend(["-FrameGen".to_string(), frame_gen.to_string()]);
        }
        let env: Vec<(String, String)> =
            self.s.leonida_more().into_iter().map(|(k, v)| (format!("RIPTIDE_{k}"), v)).collect();
        let root = std::env::var_os("SystemRoot").map_or_else(|| PathBuf::from(r"C:\Windows"), PathBuf::from);
        let powershell = root.join(r"System32\WindowsPowerShell\v1.0\powershell.exe");
        // Every Leonida run keeps its own log (leonida-loglari\), so a run that
        // ends with the PC is not overwritten by the next start's.
        let logs = self.base_dir().join("leonida-loglari");
        let _ = std::fs::create_dir_all(&logs);
        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_secs());
        let log = logs.join(format!("leonida-{stamp}.log"));
        self.logfile = std::fs::File::create(&log).ok();
        self.push(Stream::Launcher, "────────────────────────────────────────");
        self.push(Stream::Launcher, format!("  Kayıt: {}", log.display()));
        self.push(Stream::Launcher, format!("▶ Leonida başlıyor ({}): {} {}", mandy.display(), powershell.display(), args.join(" ")));
        for (k, v) in &env {
            self.push(Stream::Launcher, format!("  {}={v}", &k["RIPTIDE_".len()..]));
        }
        self.push(
            Stream::Launcher,
            "  (İlk açılışta Leonida oyunun bütün gölgelendiricilerini çevirir: uzun sürebilir; sonrakiler hızlıdır.)",
        );
        let c = ctx.clone();
        match runner::spawn(&powershell, &args, &env, self.tx.clone(), move || {
            c.request_repaint_after(std::time::Duration::from_millis(100))
        }) {
            Ok(child) => {
                self.running = Some(Running {
                    task: Task::Play,
                    child,
                    started: std::time::Instant::now(),
                });
                self.status = format!("{} {}", task_label(Task::Play, t), t.running_suffix);
                self.at_launch = Some(self.s.clone());
            }
            Err(e) => {
                self.push(Stream::Launcher, format!("✖ {}: {e}", t.start_failed));
                self.status = t.start_failed.into();
                if !self.s.simple_mode {
                    self.tab = Tab::Log;
                }
            }
        }
    }

    fn stop(&mut self) {
        let t = i18n::strings(self.s.language);
        let task = self.running.as_mut().map(|r| {
            // Leonida runs under PowerShell (its script starts leonida.exe):
            // the whole tree goes, not only the process we started.
            if let Ok(mut kill) = std::process::Command::new("taskkill")
                .args(["/PID", &r.child.id().to_string(), "/T", "/F"])
                .creation_flags(hw::CREATE_NO_WINDOW)
                .spawn()
            {
                let _ = kill.wait();
            }
            let _ = r.child.kill();
            r.task
        });
        if let Some(task) = task {
            self.push(Stream::Launcher, format!("■ {} durduruldu", task_label(task, t)));
        }
    }

    fn poll(&mut self, ctx: &egui::Context) {
        while let Ok(l) = self.rx.try_recv() {
            // The game's window was given F1 (VICTORY_LAUNCHER_KEYS): the
            // in-game menu opens or closes.
            if l.stream == Stream::Out && l.text.trim() == "victory-key F1" {
                self.menu_open = !self.menu_open;
                let what = if self.menu_open { "açılıyor" } else { "kapanıyor" };
                self.push(Stream::Launcher, format!("F1: oyun menüsü {what}"));
                ctx.request_repaint();
                continue;
            }
            self.add_line(l);
        }
        let done = match self.running.as_mut() {
            Some(r) => match r.child.try_wait() {
                Ok(Some(st)) => Some((r.task, st.code(), r.started.elapsed())),
                Ok(None) => None,
                Err(_) => Some((r.task, None, r.started.elapsed())),
            },
            None => None,
        };
        if let Some((task, code, took)) = done {
            self.running = None;
            if task == Task::Play {
                self.menu_open = false;
                self.at_launch = None;
                if std::mem::take(&mut self.restart) {
                    self.push(Stream::Launcher, "↻ Yeni ayarlarla yeniden başlıyor".to_string());
                    self.play(ctx);
                    return;
                }
            }
            let t = i18n::strings(self.s.language);
            let tl = task_label(task, t);
            let secs = took.as_secs();
            let msg = match code {
                Some(0) => format!("✔ {tl} ({}:{:02})", secs / 60, secs % 60),
                Some(c) => {
                    let hex = c as u32;
                    format!("✖ {tl}: 0x{hex:08X}{}", exit_reason(hex))
                }
                None => format!("■ {tl}"),
            };
            self.status = msg.clone();
            self.push(Stream::Launcher, msg);
            if code == Some(0) {
                if task == Task::Shaders
                    && let Some(stamp) = self.shader_stamp.take()
                {
                    let _ = std::fs::write(self.stamp_path(), stamp);
                }
                if let Some(next) = self.queue.pop_front() {
                    self.start(next, ctx);
                }
            } else if !self.queue.is_empty() {
                self.queue.clear();
                self.push(Stream::Launcher, "✖ Hazırlık yarıda kaldı; oyun başlatılmadı.".to_string());
            }
        }
    }

    fn mark_custom(&mut self, changed: bool) {
        if changed {
            self.s.active_saved.clear();
        }
        if changed && self.s.profile != Profile::Custom {
            self.s.profile = Profile::Custom;
        }
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let poll_ctx = ui.ctx().clone();
        self.poll(&poll_ctx);
        let ctx = ui.ctx().clone();
        if self.running.is_some() {
            ctx.request_repaint_after(std::time::Duration::from_millis(250));
        }

        self.ensure_art(&ctx);
        egui::Panel::left("nav")
            .resizable(false)
            .exact_size(SIDEBAR)
            .frame(egui::Frame::new().fill(PANEL))
            .show(ui, |ui| self.nav(ui));

        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(BG))
            .show(ui, |ui| self.center(ui, &ctx));

        if self.menu_open {
            // A minimized launcher hides the windows it owns (the menu) on
            // Windows, and runs no frames: `f1_arrived` brought it up from
            // the reading thread; the menu opens on a frame where it is up.
            if ctx.input(|i| i.viewport().minimized == Some(true)) {
                show_launcher(true);
                ctx.request_repaint_after(std::time::Duration::from_millis(50));
            } else {
                self.game_menu(&ctx);
            }
        }

        shot_for_review(&ctx);

        if self.s != self.saved {
            // Live settings (the controls file) reach a running game at once.
            if self.running.is_some() && self.s.foxhound {
                let _ = self.s.write_controls();
            }
            // ... and the priority.
            if (self.s.above_normal_priority, self.s.high_priority) != (self.saved.above_normal_priority, self.saved.high_priority)
                && let Some(r) = self.running.as_ref().filter(|r| r.task == Task::Play)
            {
                set_priority(&r.child, &self.s);
            }
            if self.running.is_none() || self.live_only_change() {
                let _ = self.s.save(&self.settings_path);
                self.saved = self.s.clone();
            }
        }
    }

    fn on_exit(&mut self) {
        let _ = self.s.save(&self.settings_path);
    }
}

/// (VICTORY_LAUNCHER_SHOT=<file.ppm>: two seconds after start the window is
/// saved there as a PPM picture and the launcher closes, to look at a design.)
fn shot_for_review(ctx: &egui::Context) {
    static ASKED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
    let Ok(path) = std::env::var("VICTORY_LAUNCHER_SHOT") else { return };
    if ctx.input(|i| i.time) > 2.0 && !ASKED.swap(true, std::sync::atomic::Ordering::Relaxed) {
        let c = ctx.clone();
        ctx.request_screenshot(move |image| {
            let [w, h] = image.size;
            let mut out = format!("P6 {w} {h} 255\n").into_bytes();
            for p in &image.pixels {
                out.extend_from_slice(&[p.r(), p.g(), p.b()]);
            }
            let _ = std::fs::write(&path, out);
            c.send_viewport_cmd(egui::ViewportCommand::Close);
            c.request_repaint();
        });
    }
    ctx.request_repaint();
}

/// `s` with what a running game takes at once (keyboard, mouse, priority)
/// and the profile's name as in `like`.
fn without_live(s: &Settings, like: &Settings) -> Settings {
    let mut a = s.clone();
    a.mouse_look = like.mouse_look;
    a.mouse_sens = like.mouse_sens;
    a.invert_y = like.invert_y;
    a.keyboard = like.keyboard;
    a.above_normal_priority = like.above_normal_priority;
    a.high_priority = like.high_priority;
    a.profile = like.profile;
    a.simple_mode = like.simple_mode;
    a.language = like.language;
    a.close_on_launch = like.close_on_launch;
    a.reopen_after_game = like.reopen_after_game;
    a
}

// ---- UI sections ---------------------------------------------------------
impl App {
    /// Whether what changed since the last save is only what a running game
    /// takes at once.
    fn live_only_change(&self) -> bool {
        without_live(&self.s, &self.saved) == self.saved
    }

    /// The settings that take effect only when the game starts again, changed
    /// since it started.
    fn restart_needed(&self) -> bool {
        let Some(at) = &self.at_launch else { return false };
        without_live(&self.s, at).env() != at.env()
    }

    /// Upscaling (the title's own, FSR, DLSS) with its mode, and frame
    /// generation (FSR, DLSS); `compact` for Simple Mode and the in-game menu.
    fn upscale_ui(&mut self, ui: &mut egui::Ui, compact: bool) -> bool {
        let t = i18n::strings(self.s.language);
        let mut changed = false;
        let s = &mut self.s;
        let label = |ui: &mut egui::Ui, title: &str, hint: &str| {
            ui.label(RichText::new(title).color(TEXT));
            if !compact {
                ui.add(egui::Label::new(RichText::new(hint).size(12.0).color(MUTED)).wrap());
            }
        };
        label(
            ui,
            t.upscaler_label,
            "Sahneyi küçük çizip çıkış boyutuna büyüten. FSR: oyunun kendi FidelityFX'i (VICTORY_FSR_PATH). DLSS: NVIDIA, Streamline klasörüyle.",
        );
        ui.horizontal_wrapped(|ui| {
            changed |= segmented(ui, &mut s.upscaler, Upscaler::Own, t.upscaler_own);
            changed |= segmented(ui, &mut s.upscaler, Upscaler::Fsr, "FSR");
            changed |= segmented(ui, &mut s.upscaler, Upscaler::Dlss, "DLSS");
        });
        ui.add_space(6.0);
        if s.upscaler != Upscaler::Own || s.framegen != FrameGen::Off {
            // The output the mode is a share of.
            let out: [f32; 2] = if s.console == Console::SeriesS {
                [1920.0, 1080.0]
            } else if s.native_1440p {
                [2560.0, 1440.0]
            } else {
                s.output
                    .split_once('x')
                    .and_then(|(w, h)| Some([w.trim().parse().ok()?, h.trim().parse().ok()?]))
                    .unwrap_or([3840.0, 2160.0])
            };
            label(ui, t.mode_field_label, "Sahnenin çıkışa oranı.");
            // Series S: the title's FSR4 takes only Quality (other sizes end
            // the game); its modes are shown, not offered.
            let fixed = s.effective_mode() != s.upscale_mode || (s.console == Console::SeriesS && s.upscaler != Upscaler::Dlss);
            ui.horizontal_wrapped(|ui| {
                for m in UpscaleMode::ALL {
                    let mut shown = s.effective_mode();
                    let ok = !fixed || m == UpscaleMode::Quality;
                    ui.add_enabled_ui(ok, |ui| {
                        if fixed {
                            segmented(ui, &mut shown, m, mode_title(m, t));
                        } else {
                            changed |= segmented(ui, &mut s.upscale_mode, m, mode_title(m, t));
                        }
                    });
                }
            });
            if fixed && !compact {
                note(
                    ui,
                    WARN,
                    "Series S: oyunun FSR4'ü yalnızca Kalite'yi (1280x720) kabul ediyor; başka modda oyun kendini kapatıyor. Daha küçük sahne için Series X ya da 'Oyunun kendi' + çözünürlük/iç ölçek kullan.",
                );
            }
            let k = s.effective_mode().scale();
            note(
                ui,
                CYAN,
                &format!(
                    "{}x{} -> {}x{} ({:.0}%)",
                    (out[0] * k).round(),
                    (out[1] * k).round(),
                    out[0],
                    out[1],
                    k * 100.0
                ),
            );
            ui.add_space(6.0);
        }
        label(
            ui,
            t.framegen_label,
            "Her gerçek karenin arasına yapay kare ekler. RTX 30'da 2X üstü için MFG Unlocker gerekir.",
        );
        ui.horizontal_wrapped(|ui| {
            changed |= segmented(ui, &mut s.framegen, FrameGen::Off, t.off);
            changed |= segmented(ui, &mut s.framegen, FrameGen::Fsr, "FSR");
            changed |= segmented(ui, &mut s.framegen, FrameGen::Dlss, "DLSS");
        });
        if s.framegen == FrameGen::Dlss {
            label(ui, t.multiplier_label, "2X = 1 ara kare, 6X = 5 ara kare (MFG).");
            ui.horizontal_wrapped(|ui| {
                for x in 2..=6u32 {
                    changed |= segmented(ui, &mut s.framegen_x, x, &format!("{x}X"));
                }
            });
        }
        // What does not go together, and what is missing.
        if !s.foxhound && (s.upscaler != Upscaler::Own || s.framegen != FrameGen::Off) {
            note(ui, WARN, "Bu özellik foxhound katmanını gerektirir.");
        }
        if !compact && s.fidelityfx_path() && s.console == Console::SeriesS {
            note(ui, MUTED, "Series S: çıkış 1920x1080 FSR4 yoluna sabitlenir.");
        }
        if !compact && s.upscaler == Upscaler::Dlss && s.console == Console::SeriesS {
            note(ui, MUTED, "Series S: oyunun FSR4'ü kabul ettiği boyutta kalır, büyütmeyi DLSS yapar; çıkış 1920x1080.");
        }
        if s.framegen == FrameGen::Dlss && s.upscaler != Upscaler::Dlss {
            note(ui, ERR, "DLSS kare üretimi için büyütücü olarak DLSS seç; çıkış 1280x720 iken kare üretimi çalışmaz.");
        }
        if s.framegen == FrameGen::Fsr && s.upscaler == Upscaler::Dlss {
            note(ui, WARN, "FSR kare üretimi FSR büyütücüsüyle çalışır.");
        }
        if s.framegen == FrameGen::Fsr {
            let dir = s.emulator(&self.launcher_dir).parent().map(|d| d.join("fsr"));
            match dir {
                Some(d) if d.join("amd_fidelityfx_loader_dx12.dll").exists() => {
                    if !compact {
                        note(ui, GOOD, "AMD FidelityFX DLL hazır (fsr/).");
                    }
                }
                _ => note(ui, ERR, "fsr/amd_fidelityfx_loader_dx12.dll eksik."),
            }
        }
        let streamline_ok = Path::new(s.streamline_dir.trim()).join("sl.interposer.dll").exists();
        if (s.upscaler == Upscaler::Dlss || s.framegen == FrameGen::Dlss) && (!compact || !streamline_ok) {
            ui.add_space(4.0);
            ui.label(RichText::new(t.streamline_label).color(TEXT));
            ui.horizontal(|ui| {
                let w = ui.available_width() - 72.0;
                changed |= ui
                    .add_sized([w, 32.0], egui::TextEdit::singleline(&mut s.streamline_dir).hint_text("…\\streamline-sdk\\bin\\x64"))
                    .changed();
                if ui.add_sized([64.0, 32.0], egui::Button::new(t.browse)).clicked()
                    && let Some(d) = rfd::FileDialog::new().set_title(t.streamline_label).pick_folder()
                {
                    s.streamline_dir = d.display().to_string();
                    changed = true;
                }
            });
            if !Path::new(s.streamline_dir.trim()).join("sl.interposer.dll").exists() {
                note(ui, WARN, t.streamline_missing);
            }
        }
        changed
    }

    /// The see-through wordmark and the beach at dusk as textures, once.
    fn ensure_art(&mut self, ctx: &egui::Context) {
        if self.art_loaded {
            return;
        }
        self.art_loaded = true;
        let load = |name: &str, bytes: &[u8]| {
            let img = eframe::icon_data::from_png_bytes(bytes).ok()?;
            let image = egui::ColorImage::from_rgba_unmultiplied([img.width as usize, img.height as usize], &img.rgba);
            Some(ctx.load_texture(name, image, egui::TextureOptions::LINEAR))
        };
        self.logo = load("logo", include_bytes!("../assets/logo-riptide.png"));
        self.backdrop = load("backdrop", include_bytes!("../assets/bg-riptide.png"));
    }

    /// The run's state: its colour and words.
    fn status_line(&self) -> (Color32, String) {
        let t = i18n::strings(self.s.language);
        if let Some(r) = &self.running {
            (GOOD, format!("{} {}", task_label(r.task, t), t.running_suffix))
        } else if self.status.starts_with('✖') || self.status == t.start_failed {
            (ERR, self.status.clone())
        } else if let Some(first) = self.problems().first() {
            (WARN, first.clone())
        } else {
            (GOOD, self.status.clone())
        }
    }

    /// A dot in the state's colour and its words.
    fn status_dot(&self, ui: &mut egui::Ui) {
        let (col, text) = self.status_line();
        ui.horizontal(|ui| {
            let (r, _) = ui.allocate_exact_size(Vec2::new(8.0, 16.0), egui::Sense::hover());
            ui.painter().circle_filled(r.center(), 3.5, col);
            ui.add(egui::Label::new(RichText::new(text).font(head(13.0)).color(TEXT.gamma_multiply(0.9))).truncate());
        });
    }

    /// Play (or stop), and with `big` the menu of the other tasks beside it.
    fn play_controls(&mut self, ui: &mut egui::Ui, ctx: &egui::Context, big: bool) {
        let t = i18n::strings(self.s.language);
        let size = if big { Vec2::new(200.0, 46.0) } else { Vec2::new(124.0, 34.0) };
        if let Some(task) = self.running.as_ref().map(|r| r.task) {
            let label = if big { format!("{} · {}", t.stop, task_label(task, t)) } else { t.stop.to_string() };
            let size = if big { Vec2::new(260.0, 46.0) } else { size };
            if pink_button(ui, &label.to_uppercase(), true, size, ERR).clicked() {
                self.restart = false;
                self.stop();
            }
        } else {
            let problems = self.problems();
            let ready = problems.is_empty();
            let r = pink_button(ui, &t.play.to_uppercase(), ready, size, ACCENT);
            let r = if ready { r } else { r.on_hover_text(problems.join("\n")) };
            if r.clicked() {
                self.play(ctx);
            }
        }
        if !big {
            return;
        }
        ui.add_space(6.0);
        let idle = self.running.is_none();
        let more = egui::Button::new(RichText::new("⋮").size(22.0).color(TEXT))
            .fill(Color32::from_rgba_unmultiplied(0x24, 0x18, 0x36, 230))
            .stroke(Stroke::new(1.0, BORDER))
            .corner_radius(CornerRadius::same(R))
            .min_size(Vec2::new(40.0, 46.0));
        let _ = egui::containers::menu::MenuButton::from_button(more).ui(ui, |ui| {
            ui.set_min_width(220.0);
            ui.add_enabled_ui(idle, |ui| {
                if ui.button(t.compile_shaders).on_hover_text(t.compile_shaders_tip).clicked() {
                    self.shader_stamp = Some(self.stamp());
                    self.start(Task::Shaders, ctx);
                }
                if ui.button(t.warm_pipelines).on_hover_text(t.warm_pipelines_tip).clicked() {
                    self.start(Task::Warm, ctx);
                }
            });
            if ui.button(t.cache_folder).clicked() {
                let dir = self.s.cache_dir.trim().to_string();
                if !dir.is_empty() {
                    let _ = std::fs::create_dir_all(&dir);
                    let _ = std::process::Command::new("explorer").arg(&dir).spawn();
                }
            }
            if !self.s.simple_mode && ui.button(t.tab_log).clicked() {
                self.tab = Tab::Log;
            }
        });
    }

    /// The sidebar: the wordmark, then the profiles (home and log) or the
    /// settings' sections, and at the foot the view mode and the language.
    fn nav(&mut self, ui: &mut egui::Ui) {
        let t = i18n::strings(self.s.language);
        if self.s.simple_mode && !Tab::SIMPLE.contains(&self.tab) {
            self.tab = Tab::Home;
        }
        let full = ui.max_rect();
        let (brand, _) = ui.allocate_exact_size(Vec2::new(full.width(), 92.0), egui::Sense::hover());
        if let Some(tex) = &self.logo {
            // The wordmark picture, the sidebar's width less its margins.
            let w = brand.width() - 32.0;
            let h = w / tex.aspect_ratio();
            let r = egui::Rect::from_min_size(egui::pos2(brand.left() + 12.0, brand.bottom() - h), Vec2::new(w, h));
            ui.painter().image(tex.id(), r, egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)), Color32::WHITE);
        } else {
            wordmark(ui.painter(), egui::pos2(brand.left() + 22.0, brand.bottom() - 2.0));
        }
        ui.add_space(22.0);

        let settings = self.tab.page() == Page::Settings;
        if !settings {
            search_box(ui, &mut self.profile_filter, t.tab_profiles);
            ui.add_space(6.0);
        }
        group_label(ui, if settings { settings_word(self.s.language) } else { t.tab_profiles });
        // The list scrolls; the foot keeps its place.
        let playing = self.running.as_ref().is_some_and(|r| r.task == Task::Play);
        let foot = if playing { 250.0 } else { 196.0 };
        egui::ScrollArea::vertical()
            .id_salt("side_list")
            .max_height((ui.available_height() - foot).max(60.0))
            .auto_shrink([false, true])
            .show(ui, |ui| {
                if settings {
                    let tabs: &[Tab] = if self.s.simple_mode { &Tab::SETTINGS_SIMPLE } else { &Tab::SETTINGS };
                    for &tab in tabs {
                        if side_item(ui, self.tab == tab, tab.label(t)).clicked() {
                            self.tab = tab;
                        }
                    }
                } else {
                    self.profile_list(ui);
                }
            });

        ui.with_layout(Layout::bottom_up(Align::Min), |ui| {
            ui.add_space(18.0);
            egui::Frame::new().inner_margin(Margin { left: 22, right: 18, top: 0, bottom: 0 }).show(ui, |ui| {
                ui.with_layout(Layout::bottom_up(Align::Min), |ui| {
                    let layer = if self.s.layer == Layer::Leonida {
                        "Leonida"
                    } else if self.s.foxhound {
                        "foxhound"
                    } else {
                        "cool_fox"
                    };
                    let ver = if APP_BUILD.is_empty() {
                    format!("{APP_TITLE} {APP_VERSION}")
                } else {
                    format!("{APP_TITLE} {APP_VERSION} ({APP_BUILD})")
                };
                ui.label(RichText::new(format!("{ver} · {}: {layer}", t.layer_prefix)).size(12.0).color(FAINT));
                    ui.add_space(10.0);
                    let resolved = self.s.language.resolve();
                    let prev_lang = self.s.language;
                    egui::ComboBox::from_id_salt("ui_language")
                        .width(ui.available_width())
                        .selected_text(self.s.language.picker_label(resolved))
                        .show_ui(ui, |ui| {
                            for lang in Language::ALL {
                                ui.selectable_value(&mut self.s.language, lang, lang.picker_label(resolved));
                            }
                        });
                    if self.s.language != prev_lang {
                        self.sync_fonts(ui.ctx());
                        if self.running.is_none() && self.status == t.ready {
                            self.status = i18n::strings(self.s.language).ready.into();
                        }
                    }
                    ui.add_space(2.0);
                    ui.label(RichText::new(t.language_label.to_uppercase()).font(head(11.0)).color(FAINT));
                    ui.add_space(10.0);
                    ui.horizontal(|ui| {
                        let simple = self.s.simple_mode;
                        let w = (ui.available_width() - 8.0) / 2.0;
                        if compact_mode_pill(ui, t.simple_mode, simple, w).clicked() {
                            self.s.simple_mode = true;
                            if !Tab::SIMPLE.contains(&self.tab) {
                                self.tab = Tab::Home;
                            }
                        }
                        if compact_mode_pill(ui, t.advanced_mode, !simple, w).clicked() {
                            self.s.simple_mode = false;
                        }
                    });
                    ui.add_space(2.0);
                    ui.label(RichText::new(t.mode_label.to_uppercase()).font(head(11.0)).color(FAINT));
                    if playing {
                        ui.add_space(14.0);
                        if quiet_button(ui, t.game_menu_btn, CYAN, ui.available_width()).clicked() {
                            self.menu_open = true;
                        }
                    }
                });
            });
        });
    }

    /// The ready and the saved profiles as a list: one click applies one.
    fn profile_list(&mut self, ui: &mut egui::Ui) {
        let t = i18n::strings(self.s.language);
        let threads = self.threads();
        let mut picked_saved: Option<usize> = None;
        let mut picked_preset: Option<Profile> = None;
        const TINTS: [Color32; 4] = [ACCENT, GOLD, SUNSET, VIOLET];
        let needle = self.profile_filter.trim().to_lowercase();
        let shown = |name: &str| needle.is_empty() || name.to_lowercase().contains(&needle);
        for (i, sp) in self.profiles.iter().enumerate() {
            if !shown(&sp.name) {
                continue;
            }
            let active = self.s.active_saved == sp.name;
            let sub = if active { t.in_use } else { t.saved_profiles };
            if profile_row(ui, active, &sp.name, sub, TINTS[(i + 1) % 4]).clicked() {
                picked_saved = Some(i);
            }
        }
        for (i, p) in [Profile::Antigravity, Profile::ThisPc, Profile::Rtx4060, Profile::Vram4, Profile::Pareto].into_iter().enumerate() {
            if !shown(profile_title(p, t)) {
                continue;
            }
            let active = self.s.active_saved.is_empty() && self.s.profile == p;
            let sub = if active { t.in_use } else { t.ready_profiles };
            if profile_row(ui, active, profile_title(p, t), sub, TINTS[i % 4]).on_hover_text(p.blurb()).clicked() {
                picked_preset = Some(p);
            }
        }
        if self.s.profile == Profile::Custom && self.s.active_saved.is_empty() {
            profile_row(ui, true, profile_title(Profile::Custom, t), t.in_use, FAINT);
        }
        if let Some(i) = picked_saved {
            self.s = self.profiles[i].applied_to(&self.s);
        } else if let Some(p) = picked_preset {
            self.s.apply_profile(p, threads);
            self.s.active_saved.clear();
        }
    }

    /// The top row: the page links at the right; off the home page, Play and
    /// the run's state at the left.
    fn top_bar(&mut self, ui: &mut egui::Ui, bar: egui::Rect, ctx: &egui::Context) {
        let t = i18n::strings(self.s.language);
        let mut pages = vec![(Page::Home, t.tab_home), (Page::Settings, settings_word(self.s.language))];
        if !self.s.simple_mode {
            pages.push((Page::Log, t.tab_log));
        }
        let here = self.tab.page();
        let y = bar.center().y;
        let mut x = bar.right() - 48.0;
        for &(page, label) in pages.iter().rev() {
            let text = label.to_uppercase();
            let galley = tracked_galley(ui.painter(), &text, display(15.0), Color32::PLACEHOLDER, 1.6);
            let rect = egui::Align2::RIGHT_CENTER.anchor_size(egui::pos2(x, y), galley.size());
            let resp = ui
                .interact(rect.expand2(Vec2::new(10.0, 12.0)), ui.scope_id().with(("page_link", page as u8)), egui::Sense::click())
                .on_hover_cursor(egui::CursorIcon::PointingHand);
            // The current page white, the others grey, brightening under the pointer.
            let lit = ui.ctx().animate_bool_with_time(resp.id.with("lit"), page == here || resp.hovered(), 0.15);
            let col = lerp(MUTED.gamma_multiply(0.85), TEXT, if page == here { 1.0 } else { lit * 0.8 });
            ui.painter().galley(rect.min, galley, col);
            if resp.clicked() {
                self.tab = match page {
                    Page::Home => Tab::Home,
                    Page::Log => Tab::Log,
                    Page::Settings => {
                        let tabs: &[Tab] = if self.s.simple_mode { &Tab::SETTINGS_SIMPLE } else { &Tab::SETTINGS };
                        if tabs.contains(&self.last_settings) { self.last_settings } else { tabs[0] }
                    }
                };
            }
            x = rect.left() - 40.0;
        }
        if here != Page::Home {
            let area = egui::Rect::from_min_max(egui::pos2(bar.left() + 44.0, y - 17.0), egui::pos2(x - 20.0, y + 17.0));
            ui.scope_builder(egui::UiBuilder::new().max_rect(area).layout(Layout::left_to_right(Align::Center)), |ui| {
                self.play_controls(ui, ctx, false);
                ui.add_space(10.0);
                self.status_dot(ui);
            });
        }
    }

    /// The home page's ground: the beach at dusk at the right, fading into
    /// black toward the text at the left and the page's foot.
    fn hero_backdrop(&self, ui: &egui::Ui, full: egui::Rect) {
        let p = ui.painter_at(full);
        p.rect_filled(full, CornerRadius::ZERO, HERO_BG);
        if let Some(tex) = &self.backdrop {
            // The Vice beach at dusk, covering the page, its sun and skyline
            // kept at the right (its left is already dark, for the text).
            let aspect = tex.aspect_ratio();
            let mut size = Vec2::new(full.height() * aspect, full.height());
            if size.x < full.width() {
                size = Vec2::new(full.width(), full.width() / aspect);
            }
            let art = egui::Rect::from_min_size(egui::pos2(full.right() - size.x, full.center().y - size.y * 0.5), size);
            p.image(tex.id(), art, egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)), Color32::WHITE);
        }
        let clear = Color32::TRANSPARENT;
        let left = egui::Rect::from_min_max(full.min, egui::pos2(full.left() + full.width() * 0.45, full.bottom()));
        hgradient(&p, left, HERO_BG.gamma_multiply(0.9), clear);
        let top = egui::Rect::from_min_max(full.min, egui::pos2(full.right(), full.top() + TOP_BAR + 30.0));
        vgradient(&p, top, &[(0.0, HERO_BG.gamma_multiply(0.85)), (1.0, clear)]);
        let foot = egui::Rect::from_min_max(egui::pos2(full.left(), full.bottom() - full.height() * 0.42), full.max);
        vgradient(&p, foot, &[(0.0, clear), (1.0, HERO_BG)]);
    }

    /// The wordmark, `width` wide.
    fn hero_logo(&self, ui: &mut egui::Ui, width: f32) {
        let aspect = self.logo.as_ref().map_or(3.0, |t| t.aspect_ratio());
        let (rect, _) = ui.allocate_exact_size(Vec2::new(width, width / aspect), egui::Sense::hover());
        if let Some(tex) = &self.logo {
            let whole = egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0));
            ui.painter().image(tex.id(), rect, whole, Color32::WHITE);
        } else {
            ui.painter().text(rect.left_center(), egui::Align2::LEFT_CENTER, APP_TITLE, display(40.0), TEXT);
        }
    }

    /// What a run will use, in a row of large values over small labels.
    fn hero_stats(&self, ui: &mut egui::Ui) {
        let t = i18n::strings(self.s.language);
        let console = match self.s.console {
            Console::SeriesS => "Series S",
            Console::SeriesX => "Series X",
        };
        let upscaler = match self.s.upscaler {
            Upscaler::Own => t.upscaler_own.to_string(),
            Upscaler::Fsr => format!("FSR {}", mode_title(self.s.effective_mode(), t)),
            Upscaler::Dlss => format!("DLSS {}", mode_title(self.s.effective_mode(), t)),
        };
        let framegen = match self.s.framegen {
            FrameGen::Off => t.off.to_string(),
            FrameGen::Fsr => "FSR 2X".to_string(),
            FrameGen::Dlss => format!("DLSS {}X", self.s.framegen_x.clamp(2, 6)),
        };
        let gpu = self.hw.lock().unwrap().as_ref().map(|h| short_gpu(&h.gpu)).unwrap_or_else(|| "…".into());
        // (The profile is the sidebar's highlighted row.)
        let stats = [
            (console.to_string(), t.console_label),
            (upscaler, t.upscaler_label),
            (framegen, t.framegen_label),
            (gpu, t.hw_gpu),
        ];
        ui.horizontal(|ui| {
            for (i, (value, label)) in stats.iter().enumerate() {
                if i > 0 {
                    let (r, _) = ui.allocate_exact_size(Vec2::new(1.0, 34.0), egui::Sense::hover());
                    ui.painter().rect_filled(r, CornerRadius::ZERO, Color32::from_white_alpha(28));
                    ui.add_space(12.0);
                }
                ui.vertical(|ui| {
                    ui.label(RichText::new(value).font(display(18.0)).color(TEXT));
                    ui.label(RichText::new(*label).size(12.5).color(MUTED));
                });
                ui.add_space(12.0);
            }
        });
    }

    fn center(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let t = i18n::strings(self.s.language);
        if self.s.simple_mode && !Tab::SIMPLE.contains(&self.tab) {
            self.tab = Tab::Home;
        }
        let tab = self.tab;
        if tab.page() == Page::Settings {
            self.last_settings = tab;
        }
        let full = ui.max_rect();
        if tab == Tab::Home {
            self.hero_backdrop(ui, full);
        }
        let bar = egui::Rect::from_min_size(full.min, Vec2::new(full.width(), TOP_BAR));
        self.top_bar(ui, bar, ctx);
        let body = egui::Rect::from_min_max(egui::pos2(full.left(), bar.bottom()), full.max);
        if tab != Tab::Home {
            ui.painter().hline(body.x_range(), body.top(), Stroke::new(1.0, BORDER));
        }
        let pad = Margin { left: 48, right: 48, top: 26, bottom: 40 };
        // A new page fades in and slides up a little (ease-out, 0.28 s).
        let now = ui.input(|i| i.time);
        if self.tab_shown != tab {
            self.tab_shown = tab;
            self.tab_since = now;
        }
        let k = ((now - self.tab_since) / 0.28).clamp(0.0, 1.0) as f32;
        let ease = 1.0 - (1.0 - k).powi(3);
        if k < 1.0 {
            ctx.request_repaint();
        }
        let moving = egui::Rect::from_min_max(body.min + Vec2::new(0.0, 16.0 * (1.0 - ease)), body.max);
        ui.scope_builder(egui::UiBuilder::new().max_rect(moving), |ui| {
            ui.multiply_opacity(ease);
            if tab == Tab::Log {
                egui::Frame::new().inner_margin(Margin { bottom: 16, ..pad }).show(ui, |ui| {
                    page_title(ui, tab.label(t), tab.blurb(t));
                    self.tools_ui(ui);
                    ui.add_space(10.0);
                    self.log_ui(ui);
                });
                return;
            }
            egui::ScrollArea::vertical()
                .id_salt(("page", tab as u8))
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    if tab == Tab::Home {
                        self.home(ui, ctx, body.height());
                        return;
                    }
                    egui::Frame::new().inner_margin(pad).show(ui, |ui| {
                        ui.set_max_width(920.0);
                        page_title(ui, tab.label(t), tab.blurb(t));
                        match tab {
                            Tab::Profiles => self.profiles_page(ui),
                            Tab::New => self.new_features(ui),
                            _ => self.settings_ui(ui, tab),
                        }
                    });
                });
        });
    }

    /// Home: the hero (the wordmark, Play, what a run will use) filling the
    /// view, and below it the game, hardware and update cards.
    fn home(&mut self, ui: &mut egui::Ui, ctx: &egui::Context, view_h: f32) {
        let t = i18n::strings(self.s.language);
        let (hero, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), view_h.max(500.0)), egui::Sense::hover());
        let col_w = (hero.width() - 96.0).clamp(320.0, 640.0);
        let area = egui::Rect::from_min_max(
            egui::pos2(hero.left() + 48.0, hero.top() + 10.0),
            egui::pos2(hero.left() + 48.0 + col_w, hero.bottom() - 40.0),
        );
        ui.scope_builder(egui::UiBuilder::new().max_rect(area).layout(Layout::bottom_up(Align::Min)), |ui| {
            self.hero_stats(ui);
            ui.add_space(20.0);
            self.status_dot(ui);
            ui.add_space(12.0);
            ui.horizontal(|ui| self.play_controls(ui, ctx, true));
            ui.add_space(20.0);
            ui.add(egui::Label::new(RichText::new(t.subtitle).size(15.0).color(TEXT.gamma_multiply(0.82))).wrap());
            ui.add_space(14.0);
            self.hero_logo(ui, col_w.min(520.0));
        });
        egui::Frame::new().inner_margin(Margin { left: 48, right: 48, top: 8, bottom: 40 }).show(ui, |ui| {
            ui.set_max_width(1100.0);
            self.home_details(ui);
        });
    }

    /// Profiles: the ready ones, the user's own saved ones (load, overwrite,
    /// delete), saving the current settings under a name, and the settings
    /// that matter most, changeable here.
    fn profiles_page(&mut self, ui: &mut egui::Ui) {
        let t = i18n::strings(self.s.language);
        let threads = self.threads();
        // Ready profiles.
        ui.label(RichText::new(t.ready_profiles).font(head(14.0)).color(CYAN));
        ui.add_space(6.0);
        ui.columns(5, |cols| {
            for (i, p) in [Profile::Antigravity, Profile::ThisPc, Profile::Rtx4060, Profile::Vram4, Profile::Pareto].into_iter().enumerate() {
                let ui = &mut cols[i];
                let selected = self.s.profile == p;
                let r = profile_card(ui, profile_title(p, t), p.blurb(), selected);
                if r.clicked() {
                    self.s.apply_profile(p, threads);
                    self.s.active_saved.clear();
                }
            }
        });
        ui.add_space(16.0);

        // Saved profiles.
        ui.label(RichText::new(t.saved_profiles).font(head(14.0)).color(CYAN));
        ui.add_space(6.0);
        let path = self.profiles_path();
        let mut changed_list = false;
        if self.profiles.is_empty() {
            note(ui, MUTED, t.no_saved_profiles);
        }
        let mut load: Option<usize> = None;
        let mut overwrite: Option<usize> = None;
        let mut delete: Option<usize> = None;
        for (i, p) in self.profiles.iter().enumerate() {
            let active = self.s.active_saved == p.name;
            egui::Frame::new()
                .fill(if active { ACCENT_DIM } else { CARD })
                .stroke(Stroke::new(if active { 2.0 } else { 1.0 }, if active { ACCENT } else { BORDER }))
                .corner_radius(CornerRadius::same(12))
                .inner_margin(Margin::same(14))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        ui.vertical(|ui| {
                            ui.set_width((ui.available_width() - 330.0).max(200.0));
                            ui.horizontal(|ui| {
                                ui.label(RichText::new(&p.name).font(head(17.0)).color(if active { ACCENT } else { TEXT }));
                                if active {
                                    badge_chip(ui, t.in_use, ACCENT);
                                }
                            });
                            ui.add(egui::Label::new(RichText::new(p.settings.summary()).size(12.5).color(MUTED)).wrap());
                        });
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            let asking = self.confirm_delete == Some(i);
                            if quiet_button(ui, if asking { t.confirm_delete } else { t.delete }, ERR, if asking { 140.0 } else { 70.0 }).clicked() {
                                if asking {
                                    delete = Some(i);
                                } else {
                                    self.confirm_delete = Some(i);
                                }
                            }
                            if quiet_button(ui, t.overwrite, SUNSET, 140.0)
                                .on_hover_text(t.overwrite)
                                .clicked()
                            {
                                overwrite = Some(i);
                            }
                            if quiet_button(ui, t.load, CYAN, 90.0).clicked() {
                                load = Some(i);
                            }
                        });
                    });
                });
            ui.add_space(8.0);
        }
        if let Some(i) = load {
            self.s = self.profiles[i].applied_to(&self.s);
            self.confirm_delete = None;
        }
        if let Some(i) = overwrite {
            let name = self.profiles[i].name.clone();
            self.profiles[i] = SavedProfile::new(&name, &self.s);
            self.s.active_saved = name;
            self.confirm_delete = None;
            changed_list = true;
        }
        if let Some(i) = delete {
            let gone = self.profiles.remove(i);
            if self.s.active_saved == gone.name {
                self.s.active_saved.clear();
            }
            self.confirm_delete = None;
            changed_list = true;
        }

        // Save the current settings.
        ui.add_space(4.0);
        card(ui, t.save_current, |ui| {
            ui.horizontal(|ui| {
                let w = ui.available_width() - 130.0;
                ui.add_sized([w, 34.0], egui::TextEdit::singleline(&mut self.profile_name).hint_text(t.profile_name_hint));
                let name = self.profile_name.trim().to_string();
                if ui.add_enabled(!name.is_empty(), quiet(t.save, GOOD, 120.0)).clicked() {
                    let p = SavedProfile::new(&name, &self.s);
                    match self.profiles.iter().position(|q| q.name.eq_ignore_ascii_case(&name)) {
                        Some(at) => self.profiles[at] = p,
                        None => self.profiles.push(p),
                    }
                    self.s.active_saved = name;
                    self.profile_name.clear();
                    changed_list = true;
                }
            });
            note(ui, MUTED, "Aynı adla kaydedersen eskisinin üzerine yazar. Oyun ve katman klasörleri profile girmez; yüklerken mevcutları korunur.");
        });
        if changed_list && let Err(e) = settings::save_profiles(&path, &self.profiles) {
            self.push(Stream::Launcher, format!("✖ Profiller kaydedilemedi: {e}"));
        }
        ui.add_space(14.0);

        // The settings that matter most, here.
        let mut changed = false;
        section(ui, t.quick_settings, |ui| {
            row(ui, "Konsol", "Series S daha hafif; bu PC için önerilen.", |ui| {
                ui.horizontal(|ui| {
                    changed |= segmented(ui, &mut self.s.console, Console::SeriesX, "Series X");
                    changed |= segmented(ui, &mut self.s.console, Console::SeriesS, "Series S");
                });
            });
            row(ui, "Çözünürlük", "Series S'te özel çözünürlük oyunun kendi büyütücüsüyle çizilir.", |ui| {
                let label = if self.s.output.is_empty() { "Oyunun kendi".to_string() } else { self.s.output.clone() };
                egui::ComboBox::from_id_salt("quick_output").selected_text(label).show_ui(ui, |ui| {
                    for (v, l) in [("1280x720", "1280x720"), ("1664x936", "1664x936"), ("1920x1080", "1920x1080"), ("2560x1440", "2560x1440"), ("", "Oyunun kendi")] {
                        changed |= ui.selectable_value(&mut self.s.output, v.to_string(), l).changed();
                    }
                });
            });
            row(ui, "Kare üretimi", "Ekrandaki FPS yaklaşık iki katı.", |ui| {
                ui.horizontal(|ui| {
                    changed |= segmented(ui, &mut self.s.framegen, FrameGen::Dlss, "DLSS");
                    changed |= segmented(ui, &mut self.s.framegen, FrameGen::Fsr, "FSR");
                    changed |= segmented(ui, &mut self.s.framegen, FrameGen::Off, "Kapalı");
                });
            });
            let mut stage = self.s.texture_stage_mb / 64;
            if count_row(ui, "Kare başına doku (×64 MB)", "Bu PC'de 2 (128 MB) test edildi. 0 = katmanın kendi.", &mut stage, 0..=8) {
                self.s.texture_stage_mb = stage * 64;
                changed = true;
            }
            changed |= slider_row(ui, "Ortam ışığı", "Karanlık yerlerin aydınlığı.", &mut self.s.ambient, 0.0..=2.0);
            note(ui, MUTED, "Diğer ayarlar Grafik, Performans ve Kontroller sayfalarında; hepsi kaydedilen profile girer.");
        });
        self.mark_custom(changed);
    }

    fn profiles_path(&self) -> PathBuf {
        self.settings_path.with_file_name("profiller.json")
    }

    /// The project's updates from GitHub: the newest changelog section and
    /// the latest commits.
    fn updates_ui(&mut self, ui: &mut egui::Ui) {
        let t = i18n::strings(self.s.language);
        let news = self.news.lock().unwrap().clone();
        let mut refresh = false;
        feature_card(ui, t.updates_title, "GITHUB", CYAN, |ui| {
            match &news {
                news::News::Loading => {
                    ui.horizontal(|ui| {
                        ui.spinner();
                        ui.label(RichText::new(t.loading_github).color(MUTED));
                    });
                }
                news::News::Failed(why) => {
                    note(ui, WARN, why);
                    refresh |= ui.add(quiet(t.retry, CYAN, 150.0)).clicked();
                }
                news::News::Ready { notes, commits } => {
                    ui.columns(2, |cols| {
                        let (l, r) = cols.split_at_mut(1);
                        let ui = &mut l[0];
                        for line in notes.iter().take(26) {
                            if let Some(t) = line.strip_prefix("## ") {
                                ui.label(RichText::new(t).font(head(18.0)).color(ACCENT));
                            } else if let Some(t) = line.strip_prefix("### ") {
                                ui.add_space(4.0);
                                ui.label(RichText::new(t).font(head(14.0)).color(CYAN));
                            } else {
                                let t = line.trim_start().trim_start_matches("- ").replace("**", "").replace('`', "");
                                ui.with_layout(Layout::top_down(Align::Min), |ui| {
                                    ui.add(egui::Label::new(RichText::new(format!("• {t}")).size(12.5).color(TEXT)).wrap());
                                });
                            }
                        }
                        if notes.len() > 26 {
                            note(ui, MUTED, "…");
                        }
                        let ui = &mut r[0];
                        ui.label(RichText::new(t.recent_changes).font(head(14.0)).color(CYAN));
                        ui.add_space(4.0);
                        for c in commits {
                            ui.horizontal_wrapped(|ui| {
                                ui.label(RichText::new(&c.date).size(12.0).color(MUTED));
                                ui.hyperlink_to(RichText::new(&c.title).size(12.5).color(TEXT), &c.url);
                            });
                        }
                    });
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        ui.hyperlink_to(RichText::new(t.all_updates).color(CYAN), news::notes_url());
                        ui.label(RichText::new("·").color(MUTED));
                        ui.hyperlink_to(RichText::new(t.github_repo).color(CYAN), news::repo_url());
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            refresh |= ui.add(quiet(t.refresh, CYAN, 110.0)).clicked();
                        });
                    });
                }
            }
        });
        if refresh {
            let ctx = ui.ctx().clone();
            news::fetch(self.news.clone(), move || ctx.request_repaint());
        }
        ui.add_space(12.0);
    }

    fn launcher_behavior_toggles(&mut self, ui: &mut egui::Ui) -> bool {
        let mut changed = toggle_row(
            ui,
            "Oyun açılınca launcher'ı kapat",
            "Oyun başladığında arka planda kaynak harcamamak için launcher otomatik kapanır.",
            &mut self.s.close_on_launch,
        );
        if self.s.close_on_launch {
            changed |= toggle_row(
                ui,
                "Oyun kapanınca launcher'ı yeniden aç",
                "Oyundan çıkınca ya da oyun çökünce launcher kendiliğinden geri gelir; çöktüyse hata kodunu gösterir.",
                &mut self.s.reopen_after_game,
            );
        }
        changed
    }

    fn home_details(&mut self, ui: &mut egui::Ui) {
        let t = i18n::strings(self.s.language);
        let simple = self.s.simple_mode;
        if !simple {
            self.updates_ui(ui);
        }
        // The profile in use; Simple Mode offers a clean 1-click switcher,
        // Advanced Mode opens the dedicated Profiles page.
        egui::Frame::new()
            .fill(CARD)
            .stroke(Stroke::new(1.0, BORDER))
            .corner_radius(CornerRadius::same(12))
            .inner_margin(Margin::same(14))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                let name = if self.s.active_saved.is_empty() {
                    profile_title(self.s.profile, t).to_string()
                } else {
                    self.s.active_saved.clone()
                };
                ui.horizontal(|ui| {
                    ui.label(RichText::new(t.profile_card_title).font(head(14.0)).color(CYAN));
                    ui.label(RichText::new(&name).font(head(18.0)).color(ACCENT));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if simple {
                            let threads = self.threads();
                            let mut picked_saved: Option<usize> = None;
                            let mut picked_preset: Option<Profile> = None;
                            egui::ComboBox::from_id_salt("simple_profile_picker")
                                .width(250.0)
                                .selected_text(name.clone())
                                .show_ui(ui, |ui| {
                                    for (i, sp) in self.profiles.iter().enumerate() {
                                        if ui.selectable_label(self.s.active_saved == sp.name, &sp.name).clicked() {
                                            picked_saved = Some(i);
                                        }
                                    }
                                    if !self.profiles.is_empty() {
                                        ui.separator();
                                    }
                                    for p in [Profile::Antigravity, Profile::ThisPc, Profile::Rtx4060, Profile::Vram4, Profile::Pareto] {
                                        let active = self.s.active_saved.is_empty() && self.s.profile == p;
                                        if ui.selectable_label(active, profile_title(p, t)).clicked() {
                                            picked_preset = Some(p);
                                        }
                                    }
                                });
                            if let Some(i) = picked_saved {
                                self.s = self.profiles[i].applied_to(&self.s);
                            } else if let Some(p) = picked_preset {
                                self.s.apply_profile(p, threads);
                                self.s.active_saved.clear();
                            }
                        } else if quiet_button(ui, t.open_profiles, CYAN, 150.0).clicked() {
                            self.tab = Tab::Profiles;
                        }
                    });
                });
                note(ui, MUTED, &self.s.summary());
            });
        ui.add_space(14.0);

        ui.columns(2, |cols| {
            let (left, right) = cols.split_at_mut(1);
            let ui = &mut left[0];
            card(ui, t.game_card_title, |ui| {
                ui.label(RichText::new(t.game_dir_label).color(MUTED));
                ui.horizontal(|ui| {
                    let w = ui.available_width() - 72.0;
                    ui.add_sized([w, 32.0], egui::TextEdit::singleline(&mut self.s.game_dir).hint_text("X:\\Games\\…"));
                    if ui.add_sized([64.0, 32.0], egui::Button::new(t.browse)).clicked()
                        && let Some(d) = rfd::FileDialog::new()
                            .set_title(t.game_dir_empty)
                            .pick_folder()
                    {
                        self.s.game_dir = d.display().to_string();
                    }
                });
                if self.s.game_dir.trim().is_empty() {
                    note(ui, MUTED, t.game_dir_empty);
                } else if self.s.game_exe().exists() {
                    note(ui, GOOD, t.game_exe_found);
                } else {
                    note(ui, ERR, t.game_exe_missing);
                }
                ui.add_space(10.0);
                ui.label(RichText::new(t.console_label).color(MUTED));
                ui.horizontal(|ui| {
                    segmented(ui, &mut self.s.console, Console::SeriesS, "Series S");
                    segmented(ui, &mut self.s.console, Console::SeriesX, "Series X");
                });
                if !simple {
                    note(ui, MUTED, t.console_hint);
                }
                ui.add_space(6.0);
                let _ = self.launcher_behavior_toggles(ui);
                ui.add_space(10.0);
                ui.label(RichText::new("Altyapı").color(MUTED));
                ui.horizontal(|ui| {
                    let victory = self.s.layer != Layer::Leonida;
                    if ui.selectable_label(victory, "VIctory (victory.exe)").clicked() {
                        self.s.layer = Layer::Ours;
                    }
                    
                });
                if self.s.layer == Layer::Leonida {
                    match self.s.leonida_dir(&self.base_dir()) {
                        Some(dir) => note(ui, GOOD, &format!("Leonida: {}", dir.display())),
                        None => note(ui, ERR, "mandy klasörü bulunamadı."),
                    }
                    note(
                        ui,
                        MUTED,
                        "Güncel Katman (motor yamaları, yoğunluk, gölge, ağaç, teller, doku koruması, ortam ışığı) Leonida'ya geçer; konsol, DLSS ve kare üretimi onun seçeneklerine çevrilir. Katmanın iç ayarları Leonida'nın kendi betiğinden gelir.",
                    );
                    if !simple {
                        ui.add_sized(
                            [ui.available_width(), 32.0],
                            egui::TextEdit::singleline(&mut self.s.leonida_dir)
                                .hint_text("mandy klasörü (boş: launcher'ın yanındaki ya da üstündeki 'mandy')"),
                        );
                    }
                }
                let emu = self.s.emulator(&self.launcher_dir);
                if self.s.layer != Layer::Leonida && (!simple || !emu.exists()) {
                    ui.add_space(10.0);
                    ui.label(RichText::new(t.layer_label).color(MUTED));
                    if emu.exists() {
                        note(ui, GOOD, &format!("{}: {}", t.found_prefix, emu.file_name().unwrap_or_default().to_string_lossy()));
                    } else {
                        note(ui, ERR, t.victory_missing);
                    }
                    if !simple {
                        ui.horizontal(|ui| {
                            let w = ui.available_width() - 72.0;
                            ui.add_sized(
                                [w, 32.0],
                                egui::TextEdit::singleline(&mut self.s.emulator_path).hint_text(t.layer_auto_hint),
                            );
                            if ui.add_sized([64.0, 32.0], egui::Button::new(t.browse)).clicked()
                                && let Some(f) = rfd::FileDialog::new().add_filter("exe", &["exe"]).pick_file()
                            {
                                self.s.emulator_path = f.display().to_string();
                            }
                        });
                    }
                }
            });
            let ui = &mut right[0];
            card(ui, t.hardware_title, |ui| {
                let hw = self.hw.lock().unwrap().clone();
                match hw {
                    None => {
                        ui.horizontal(|ui| {
                            ui.spinner();
                            ui.label(RichText::new(t.detecting).color(MUTED));
                        });
                    }
                    Some(h) => {
                        kv(ui, t.hw_cpu, &h.cpu);
                        kv(ui, t.hw_cores, &format!("{} / {}", h.cores, h.threads));
                        kv(ui, t.hw_gpu, &h.gpu);
                        kv(ui, t.hw_vram, &format!("{:.0} GB", h.vram_gb));
                        if !simple {
                            kv(ui, t.hw_driver, &h.driver);
                        }
                        kv(ui, t.hw_ram, &format!("{:.0} GB · {} MHz", h.ram_gb.round(), h.ram_mhz));
                        if !h.avx2 {
                            ui.add_space(6.0);
                            note(ui, ERR, t.hw_no_avx2);
                        }
                        if !simple && h.ram_gb > 0.0 && h.ram_gb < 24.0 {
                            ui.add_space(4.0);
                            note(ui, WARN, t.hw_ram_warn);
                        }
                    }
                }
            });
            ui.add_space(12.0);
            card(ui, t.in_game_title, |ui| {
                note(ui, CYAN, t.in_game_hint);
                ui.add_space(4.0);
                note(ui, TEXT, t.f3_drive_hint);
                ui.add_space(4.0);
                note(ui, TEXT, t.f4_hud_hint);
            });
        });
    }

    /// What the new layer (foxhound with our fixes) brings, in one place.
    fn new_features(&mut self, ui: &mut egui::Ui) {
        let mut changed = false;
        let leonida = self.s.layer == Layer::Leonida;
        let found = self.s.leonida_dir(&self.base_dir());
        let badge = if leonida { "LEONIDA" } else { "VICTORY" };
        feature_card(ui, "ALTYAPI: OYUNU ÇALIŞTIRAN KATMAN", badge, if leonida { CYAN } else { GOOD }, |ui| {
            ui.horizontal(|ui| {
                if ui.selectable_label(!leonida, RichText::new("  VIctory (victory.exe)  ").size(15.0)).clicked() && leonida {
                    self.s.layer = Layer::Ours;
                    changed = true;
                }
                if ui.selectable_label(leonida, RichText::new("  Leonida (mandy)  ").size(15.0)).clicked() && !leonida {
                    self.s.layer = Layer::Leonida;
                    changed = true;
                }
            });
            ui.add_space(6.0);
            if self.s.layer == Layer::Leonida {
                match &found {
                    Some(dir) => note(ui, GOOD, &format!("Leonida: {}", dir.display())),
                    None => note(ui, ERR, "Leonida (mandy) klasörü bulunamadı: aşağıya yolunu yaz."),
                }
                note(
                    ui,
                    MUTED,
                    "Performans sayfasındaki motor ayarları (LOD, eleme, gölge, ağaç, yoğunluk, streaming havuzu, dünya mesafesi), çizim kesmeleri (ağaç, gölge, yansıma, tel, uzak trafik ışıkları), doku koruması ve ortam ışığı Leonida'ya geçer. Konsol, DLSS ve kare üretimi onun seçeneklerine çevrilir. İlk açılışta Leonida gölgelendiricileri ve pipeline'ları hazırlar (uzun sürebilir).",
                );
                let before = self.s.leonida_dir.clone();
                ui.add_sized(
                    [ui.available_width(), 32.0],
                    egui::TextEdit::singleline(&mut self.s.leonida_dir)
                        .hint_text("mandy klasörü (boş: launcher'ın yanındaki ya da üstündeki 'mandy')"),
                );
                changed |= self.s.leonida_dir != before;
            } else {
                note(ui, MUTED, "victory.exe: foxhound tabanlı katman ve bizim yamalarımız (aşağıdaki kart).");
            }
        });
        ui.add_space(12.0);
        feature_card(ui, "FSR / DLSS: BÜYÜTME VE KARE ÜRETİMİ", "DENENDİ", GOOD, |ui| {
            changed |= self.upscale_ui(ui, false);
        });
        ui.add_space(12.0);
        feature_card(ui, "FOXHOUND KATMANI", "AÇIK", GOOD, |ui| {
            changed |= toggle_row(
                ui,
                "foxhound modunu kullan",
                "readmet3xt-lab/foxhound tabanlı katman ve bizim yamalarımız. Kapatılırsa eski cool_fox ayar seti kullanılır.",
                &mut self.s.foxhound,
            );
            ui.add_space(4.0);
            for (title, text) in [
                ("Sahne geçişinde donma yok", "Yeni görünümler arka planda kopyalanır (VICTORY_SOFT_VIEWS=copies)."),
                ("Hazırlık sırası", "Oyna'ya basınca: gölgelendiriciler (gerekirse) → pipeline ısıtma → oyun."),
                ("Daha ucuz eşitleme", "Tanımlayıcı eşitlemesi gönderimde ve yerinde yapılır."),
                ("Klavye ve fare dosyası", "Ayarlar oyun açıkken anında okunur (Kontroller sayfası, F1 menüsü)."),
                ("Bizim yamalar", "Donma koruması kapalı, bellek dolunca bekleme, küçük paketlerle doku yükleme, menüde hızlı yükleme."),
            ] {
                bullet(ui, title, text);
            }
        });
        ui.add_space(12.0);
        feature_card(ui, "OYUN İÇİ MENÜ", "F1", CYAN, |ui| {
            note(
                ui,
                TEXT,
                "Oyun penceresinde F1: bu launcher'ın oyun menüsü oyunun üstünde açılır. F1 ya da Esc ile oyuna dönülür.",
            );
            bullet(ui, "Anında", "Fareyle kamera, hassasiyet, Y eksenini ters çevirme.");
            bullet(ui, "Yeniden başlatınca", "FSR kare üretimi, çözünürlük, ortam ışığı; menüdeki tek tuş oyunu bu ayarlarla yeniden açar.");
        });
        self.mark_custom(changed);
    }

    fn settings_ui(&mut self, ui: &mut egui::Ui, tab: Tab) {
        let t = i18n::strings(self.s.language);
        let mut changed = false;
        if tab == Tab::Performance {

        section(ui, "Başlatıcı", |ui| {
            let _ = self.launcher_behavior_toggles(ui);
        });

        section(ui, "İşlemci", |ui| {
            row(
                ui,
                t.priority_label,
                "Windows'un oyuna verdiği öncelik. Oyun açıkken de anında değişir. Bu PC'de normal önerilir; yüksek, masaüstünü yavaşlatabilir.",
                |ui| {
                    changed |= priority_picker(ui, &mut self.s, t);
                },
            );
            changed |= toggle_row(
                ui,
                "Hızlı çekirdeklerde tut",
                "Oyun iş parçacıkları en hızlı çekirdeklere sabitlenir (VICTORY_FAST_CORES).",
                &mut self.s.fast_cores,
            );
            changed |= count_row(
                ui,
                "Pipeline işçileri",
                "Arka planda gölgelendirici pipeline'ı derleyen iş parçacıkları. Az iş parçacıklı CPU'da 2 önerilir (VICTORY_PIPELINE_WORKERS).",
                &mut self.s.pipeline_workers,
                0..=8,
            );
            changed |= toggle_row(
                ui,
                "Komut listelerini ayrı iş parçacıklarında çevir",
                "Çizim komutları VIctory'nin kendi iş parçacıklarında çevrilir (VICTORY_THIN). NVIDIA'da kapalı önerilir: açıkken yüz derisi çizilmeyebilir.",
                &mut self.s.thin,
            );
            ui.add_enabled_ui(self.s.thin, |ui| {
                changed |= count_row(
                    ui,
                    "Çeviri iş parçacıkları",
                    "VICTORY_THIN_THREADS. Varsayılan çekirdek sayısına göre seçilir.",
                    &mut self.s.thin_threads,
                    0..=8,
                );
            });
            changed |= count_row(
                ui,
                "Bellek eşleme iş parçacıkları",
                "Akış (streaming) için bellek eşleyen iş parçacıkları (VICTORY_MAP_THREADS).",
                &mut self.s.map_threads,
                1..=4,
            );
            changed |= toggle_row(
                ui,
                "Asenkron gönderim",
                "GPU gönderimlerini ayrı bir iş parçacığı hazırlar. Bir iş parçacığı daha kullanır; 6 iş parçacıklı CPU'da yavaşlatabilir (VICTORY_ASYNC_SUBMIT).",
                &mut self.s.async_submit,
            );
        });

        section(ui, "Dokular ve akış", |ui| {
            changed |= toggle_row(
                ui,
                "Dokuları bekleme",
                "Doku yüklenmesi beklenmez, kare zamanında çizilir; anlık bulanıklık olabilir ama takılma azalır (VICTORY_TEXTURE_NO_WAIT).",
                &mut self.s.texture_no_wait,
            );
            changed |= toggle_row(
                ui,
                "Önden yükleme",
                "Yüklemeler bir kare önceden başlatılır (VICTORY_UPLOAD_AHEAD).",
                &mut self.s.upload_ahead,
            );
            changed |= toggle_row(
                ui,
                "Mip seviyelerini gerektikçe yükle",
                "Doku kopyaları ekran kartı belleğini seviye seviye alır (VICTORY_LEVELS_ON_DEMAND).",
                &mut self.s.levels_on_demand,
            );
            changed |= toggle_row(
                ui,
                "Pipeline'ları kaydet",
                "Oyunun kullandığı pipeline'lar not edilir; böylece \"Pipeline'ları ısıt\" bunları sonraki oyundan önce hazırlar (VICTORY_PIPELINE_BOOK).",
                &mut self.s.pipeline_book,
            );
            changed |= toggle_row(
                ui,
                "Pipeline için kareyi bekletme",
                "Hazır olmayan pipeline'ı bekleyip kareyi durdurmaz; o çizim bir kare atlanır (VICTORY_PIPELINE_WAIT_MS=0).",
                &mut self.s.pipeline_no_wait,
            );
            changed |= toggle_row(
                ui,
                "Shader kitaplığını sonra kaydet",
                "Derlenen shader'lar diske oyun sırasında değil sonra yazılır (VICTORY_LIBRARY_STORE_LATER).",
                &mut self.s.library_store_later,
            );
        });

        section(ui, "Ortak bellek denemeleri (Xbox gibi)", |ui| {
            note(
                ui,
                CYAN,
                "Xbox'ta işlemci ve ekran kartı tek belleği paylaşır; PC'de katman aradaki kopyaları taklit eder. Bunlar o kopyaları azaltan denemeler: her birini aynı yerde açık/kapalı deneyip FPS'i karşılaştır.",
            );
            row(
                ui,
                "Ekran kartı belleği pencereleri",
                "Oyunun tampon dışı bellek pencereleri doğrudan ekran kartı belleğinde, işlemci oraya yazar: RAM kopyası ve kopyalama adımı yok (VICTORY_WINDOWS_BAR_MB). Bu PC'de destekleniyor (11 GB/s). Otomatik: VIctory-NVIDIA bu PC'de 3 GB açar, bizim katman kapalı tutar.",
                |ui| {
                    ui.horizontal(|ui| {
                        changed |= segmented(ui, &mut self.s.rebar_windows, RebarWindows::Off, "Kapalı");
                        changed |= segmented(ui, &mut self.s.rebar_windows, RebarWindows::On, "Açık (3 GB)");
                        changed |= segmented(ui, &mut self.s.rebar_windows, RebarWindows::Auto, "Otomatik");
                    });
                },
            );
            row(
                ui,
                "Küçük kopyaları birleştir",
                "Ekran kartına giden on binlerce küçük parça, aralarındaki küçük boşluklarla birlikte daha az ve daha büyük parça olarak gider (VICTORY_UM_COALESCE_KB). Her iki katmanda çalışır.",
                |ui| {
                    ui.horizontal(|ui| {
                        for (kb, label) in [(64u32, "64 KB"), (16, "16 KB"), (4, "4 KB"), (0, "Kapalı")] {
                            changed |= segmented(ui, &mut self.s.coalesce_kb, kb, label);
                        }
                    });
                },
            );
            changed |= toggle_row(
                ui,
                "Kart kopyalarını normal RAM'de tut",
                "Kart kopyalarının işlemci tarafı, sürücünün kilitli paylaşılan belleği yerine normal RAM'de (VICTORY_CARD_CPU_HEAP). Üç katmanda da çalışır.",
                &mut self.s.card_cpu_heap,
            );
        });
        section(ui, "Bellek ve işlemci (16 GB RAM)", |ui| {
            changed |= toggle_row(
                ui,
                "Hız paketi",
                "VIctory-NVIDIA'nın 6 çekirdekte ölçtüğü ayarlardan bu katmanda olanlar: kilitsiz sayfa hataları, Resizable BAR ile 512 MB kart penceresi (bu kartta açık), 128 KB'tan büyük tamponlar yazma-birleştirmeli. Bu PC'de denendi ve çalışıyor (FAULT_UNLOCKED, WINDOWS_BAR_MB, WC_NO_BACK_MIN_KB).",
                &mut self.s.perf_pack,
            );
            changed |= count_row(
                ui,
                "Ekran kartı belleği sınırı (GB)",
                "Katmanın plan yaptığı en çok kart belleği; 0 = Windows'un verdiği. Düşük tutmak, kartın PC belleğine taşmasını önler (VICTORY_VRAM_BUDGET_MB, foxhound).",
                &mut self.s.vram_limit_gb,
                0..=24,
            );
            let mut stage = self.s.texture_stage_mb / 64;
            if count_row(
                ui,
                "Kare başına doku yükleme (×64 MB)",
                "Her karede yüklenen doku miktarı. 0 = emülatörün kendi (düşük RAM'de 128 MB) önerilir. 16 GB RAM'de 6 (384 MB) belleği tüketip oyunu çökertti; artıracaksan en fazla 2-3 dene (VICTORY_TEXTURE_STAGE_MB).",
                &mut stage,
                0..=16,
            ) {
                self.s.texture_stage_mb = stage * 64;
                changed = true;
            }
            let mut gb = self.s.texture_budget_mb / 1024;
            if count_row(
                ui,
                "Doku bütçesi (GB)",
                "Ekran kartında tutulan dokuların üst sınırı; kartın her MB'ı Windows'ta RAM taahhüdüne de yazılır. Düşük tutulursa kaplamalar sırada bekler, yüksek tutulursa bellek biter. 16 GB RAM'de 4 önerilir, 0 = emülatörün kendi sınırı (VICTORY_TEXTURE_BUDGET_MB).",
                &mut gb,
                0..=12,
            ) {
                self.s.texture_budget_mb = gb * 1024;
                changed = true;
            }
            changed |= toggle_row(
                ui,
                "Sürücünün arka plan derlemesini kapat",
                "Sürücü dakikalarca shader'ları yeniden derlemez; dolu bir işlemcide kare süresini kısaltır (VICTORY_D3D12_BACKGROUND=0).",
                &mut self.s.no_driver_background,
            );
            changed |= toggle_row(
                ui,
                "Kartı sürekli uyanık tut",
                "Kartta hiç durmayan bir hesaplama döngüsü çalıştırır. RTX 3060'ta yükleme ekranında kartı %78 meşgul edip kareyi 458 ms'ye çıkardı ve masaüstünü dondurdu; kapalı kalsın (VICTORY_CARD_AWAKE).",
                &mut self.s.card_awake,
            );
        });

        section(ui, "Çizim yamaları (yeni sürüm)", |ui| {
            changed |= toggle_row(
                ui,
                "Port 6: yazma koruması kilidi",
                "Kare başına 2-5 ms kazandırır, tüm test edilen kartlarda güvenli (VICTORY_PORT_GUARD).",
                &mut self.s.port_guard,
            );
            changed |= toggle_row(
                ui,
                "Port 7: günlük bölme",
                "Port 6 ile birlikte kare başına birkaç ms kazandırır (VICTORY_PORT_JOURNAL).",
                &mut self.s.port_journal,
            );
            changed |= toggle_row(
                ui,
                "Port 1: sabitler yerinde okunur",
                "Oyunun 174 MB'lık sabit yığını her karede kopyalanmaz; işlemcinin karta beklemesi ~110 ms azalır. Sorun çıkarsa kapat (VICTORY_PORT_CONSTANTS).",
                &mut self.s.port_constants,
            );
            changed |= toggle_row(
                ui,
                "Doku yazma koruması",
                "Açıkken bazı derilerde ve telefonda renk gürültüsü görülebilir; kapalı önerilir (VICTORY_TEXTURE_GUARD).",
                &mut self.s.texture_guard,
            );
            changed |= toggle_row(
                ui,
                "Parçalı birleştirme",
                "NVIDIA'da açılış videosunda kareleri tekrarlar; NVIDIA'da kapalı önerilir (VICTORY_JOIN_PARTS).",
                &mut self.s.join_parts,
            );
        });

        }
        if tab == Tab::Controls {
        section(ui, t.sec_controls, |ui| {
            changed |= toggle_row(
                ui,
                t.keyboard_mouse,
                t.keyboard_mouse_hint,
                &mut self.s.keyboard,
            );
            changed |= toggle_row(
                ui,
                t.mouse_look,
                t.mouse_look_hint,
                &mut self.s.mouse_look,
            );
            if self.s.mouse_look {
                changed |= slider_row(ui, t.mouse_sens, t.mouse_sens_hint, &mut self.s.mouse_sens, 0.25..=4.0);
                changed |= toggle_row(
                    ui,
                    t.invert_y,
                    t.invert_y_hint,
                    &mut self.s.invert_y,
                );
            }
            note(ui, CYAN, t.controls_live_note);
        });
        section(ui, t.sec_ingame_menu, |ui| {
            note(ui, TEXT, t.ingame_menu_note);
            ui.add_space(6.0);
            ui.label(RichText::new(t.driving_mode_title).strong().color(CYAN));
            note(ui, MUTED, t.driving_mode_desc);
            ui.add_space(4.0);
            note(ui, TEXT, t.f4_hud_hint);
        });

        }
        if tab == Tab::Graphics {
        if self.s.simple_mode {
            section(ui, t.sec_upscale, |ui| {
                changed |= self.upscale_ui(ui, true);
            });
            section(ui, t.sec_display, |ui| {
                row(ui, t.window_label, "", |ui| {
                    ui.horizontal(|ui| {
                        changed |= segmented(ui, &mut self.s.display, Display::Windowed, t.win_windowed);
                        changed |= segmented(ui, &mut self.s.display, Display::Borderless, t.win_borderless);
                        changed |= segmented(ui, &mut self.s.display, Display::Fullscreen, t.win_fullscreen);
                    });
                });
                row(ui, t.framerate_label, "", |ui| {
                    ui.horizontal(|ui| {
                        changed |= segmented(ui, &mut self.s.frame_rate, FrameRate::Fps60, "60");
                        changed |= segmented(ui, &mut self.s.frame_rate, FrameRate::Fps40, "40");
                        changed |= segmented(ui, &mut self.s.frame_rate, FrameRate::Title, t.fps_title);
                    });
                });
                if !(self.s.fidelityfx_path() && self.s.console == Console::SeriesS) {
                    row(ui, t.resolution_label, "", |ui| {
                        let label = if self.s.output.is_empty() { t.res_own.to_string() } else { self.s.output.clone() };
                        egui::ComboBox::from_id_salt("simple_output")
                            .selected_text(label)
                            .show_ui(ui, |ui| {
                                for (v, l) in [
                                    ("1280x720", "1280x720"),
                                    ("1664x936", "1664x936"),
                                    ("1920x1080", "1920x1080"),
                                    ("2560x1440", "2560x1440"),
                                    ("", t.res_own),
                                ] {
                                    changed |= ui.selectable_value(&mut self.s.output, v.to_string(), l).changed();
                                }
                            });
                    });
                }
                changed |= slider_row(ui, t.ambient_label, t.ambient_hint, &mut self.s.ambient, 0.0..=2.0);
                changed |= toggle_row(ui, t.show_hud_t, t.show_hud_h, &mut self.s.show_hud);
            });
            section(ui, t.sec_lod, |ui| {
                // Only the exact values of a preset light it up; anything else is custom (none lit).
                let near = |a: f32, b: f32| (a - b).abs() < 0.01;
                let mut preset: u8 = if self.s.lod_scale < 0.05 && self.s.small_cull <= 1.0 && self.s.vehicle_lod_bias == 0.0 {
                    0
                } else if near(self.s.lod_scale, 0.35) && near(self.s.small_cull, 2.0) && near(self.s.vehicle_lod_bias, 0.5) {
                    1
                } else if near(self.s.lod_scale, 0.25) && near(self.s.small_cull, 3.0) && near(self.s.vehicle_lod_bias, 1.0) {
                    2
                } else {
                    255
                };
                row(ui, t.lod_preset_label, t.lod_preset_hint, |ui| {
                    ui.horizontal_wrapped(|ui| {
                        if segmented(ui, &mut preset, 0, t.lod_stock) {
                            self.s.lod_scale = 0.0;
                            self.s.small_cull = 0.0;
                            self.s.vehicle_lod_bias = 0.0;
                            self.s.low_shadows.clear();
                            changed = true;
                        }
                        if segmented(ui, &mut preset, 1, t.lod_balanced) {
                            self.s.lod_scale = 0.35;
                            self.s.small_cull = 2.0;
                            self.s.vehicle_lod_bias = 0.5;
                            self.s.low_shadows = "1280".into();
                            changed = true;
                        }
                        if segmented(ui, &mut preset, 2, t.lod_fast) {
                            self.s.lod_scale = 0.25;
                            self.s.small_cull = 3.0;
                            self.s.vehicle_lod_bias = 1.0;
                            self.s.low_shadows = "1024".into();
                            changed = true;
                        }
                    });
                });
                changed |= toggle_row(
                    ui,
                    "Ağaçları gizle (FPS artışı)",
                    "Ağaç ve yaprak çizimlerini atlar (VICTORY_NO_TREES=1).",
                    &mut self.s.no_trees,
                );
                changed |= toggle_row(
                    ui,
                    "Elektrik ve telefon tellerini gizle (FPS artışı)",
                    "Tellerin çizimlerini atlar; ufka bakarken çizim sayısını düşürür (VICTORY_NO_CABLES=1).",
                    &mut self.s.no_cables,
                );
                changed |= toggle_row(
                    ui,
                    "Gölgeleri kapat (FPS artışı)",
                    "Gölge çizimlerini atlar, atlası 512 px ve tek kaskada düşürür (VICTORY_NO_SHADOWS=1).",
                    &mut self.s.no_shadows,
                );
                changed |= toggle_row(
                    ui,
                    "Yansımaları kapat (FPS artışı)",
                    "Ayna ikinci çizimlerini, yansıma GBuffer ve ekran-uzayı yansımalarını (SSR) atlar (VICTORY_NO_REFLECTIONS=1).",
                    &mut self.s.no_reflections,
                );
                changed |= toggle_row(
                    ui,
                    "16 GB RAM tasarrufu (LITE)",
                    "Gölge pencerelerini küçültür ve dokuları daha erken yükler; sahne geçişlerinde RAM kullanımını düşürür (VICTORY_WINDOW_KB=512, VICTORY_WINDOW_TAILS=1, VICTORY_EARLY_TEXTURES_MS=100).",
                    &mut self.s.ram16,
                );
                changed |= toggle_row(
                    ui,
                    "Trafik ve uzak araç yükünü azalt",
                    "Uzak trafik ışıklarını atlar, araç LOD kaydırma 0 ise onu +3.5 yapar (kaydırıcıda seçtiğin değer önceliklidir) ve alt sistem iterasyon bütçesini düşürür (VICTORY_ITER_TIER=0).",
                    &mut self.s.low_traffic,
                );
                changed |= density_row(
                    ui,
                    "simple_veh_density",
                    "Araç yoğunluğu",
                    "Sokak ve park edilmiş araç sayısını ölçekler; işlemci yükünü azaltır (VICTORY_VEHICLE_DENSITY).",
                    &mut self.s.vehicle_density,
                );
                changed |= density_row(
                    ui,
                    "simple_ped_density",
                    "Yaya yoğunluğu",
                    "Ortam ve senaryo yaya sayısını ölçekler; işlemci yükünü azaltır (VICTORY_PED_DENSITY).",
                    &mut self.s.ped_density,
                );
                changed |= stream_pool_row(ui, "simple_stream_pool", &mut self.s.stream_pool_mb);
                changed |= world_dist_row(ui, "simple_world_dist", &mut self.s.world_dist_scale);
            });
            section(ui, "Başlatıcı", |ui| {
                let _ = self.launcher_behavior_toggles(ui);
            });
        } else {
        section(ui, t.sec_upscale, |ui| {
            changed |= self.upscale_ui(ui, false);
        });
        section(ui, t.sec_display, |ui| {
            row(ui, t.window_label, "Oyunun penceresi nasıl gösterilsin (VICTORY_DISPLAY). Gerçek özel tam ekran yok.", |ui| {
                ui.horizontal(|ui| {
                    changed |= segmented(ui, &mut self.s.display, Display::Windowed, t.win_windowed);
                    changed |= segmented(ui, &mut self.s.display, Display::Borderless, t.win_borderless);
                    changed |= segmented(ui, &mut self.s.display, Display::Fullscreen, t.win_fullscreen);
                });
            });
            row(
                ui,
                t.framerate_label,
                "Oyuna söylenen hız (kendi ayarı 30). Oyun hızlanmaz, yalnızca akıcılaşır; bu PC 30'a ulaşmıyorsa fark etmez (VICTORY_FRAME_INTERVAL_MS).",
                |ui| {
                    ui.horizontal(|ui| {
                        changed |= segmented(ui, &mut self.s.frame_rate, FrameRate::Fps60, "60");
                        changed |= segmented(ui, &mut self.s.frame_rate, FrameRate::Fps40, "40");
                        changed |= segmented(ui, &mut self.s.frame_rate, FrameRate::Title, t.fps_title);
                    });
                },
            );
            if self.s.console == Console::SeriesX {
                changed |= toggle_row(
                    ui,
                    "Series X: yerel 1440p (foxhound)",
                    "Oyun 4K yerine doğrudan 2560x1440 çıkış verir; foxhound'da test edilen ayar. Açıkken aşağıdaki çözünürlük kullanılmaz (VICTORY_NATIVE_1440P).",
                    &mut self.s.native_1440p,
                );
            }
            changed |= toggle_row(ui, t.show_hud_t, t.show_hud_h, &mut self.s.show_hud);
        });
        section(ui, t.sec_picture, |ui| {
            if self.s.fidelityfx_path() && self.s.console == Console::SeriesS {
                note(ui, SUNSET, "FSR modu ya da FSR kare üretimi açık: Series S'te çıkış 1920x1080 FSR4'e sabitlenir, aşağıdaki çözünürlük ve iç ölçek kullanılmaz.");
            }
            if self.s.console == Console::SeriesS {
                note(
                    ui,
                    WARN,
                    "Series S: FSR4 yalnızca 1920x1080 kabul eder. Başka çözünürlük ya da iç ölçek seçilirse oyunun kendi upscaler'ına geçilir (VICTORY_UPSCALER=6).",
                );
            }
            row(
                ui,
                "Çözünürlük",
                "Oyunun çıkış boyutu; içeride 2/3'ünde çizer (1920x1080 → 1280x720). En büyük FPS kazancı buradan gelir (VICTORY_OUTPUT, yalnızca Series X).",
                |ui| {
                    let label = if self.s.output.is_empty() { "Oyunun kendi (4K)".to_string() } else { self.s.output.clone() };
                    egui::ComboBox::from_id_salt("output")
                        .selected_text(label)
                        .show_ui(ui, |ui| {
                            for (v, l) in [
                                ("1280x720", "1280x720 (en hızlı)"),
                                ("1664x936", "1664x936"),
                                ("1920x1080", "1920x1080 (önerilen)"),
                                ("2560x1440", "2560x1440"),
                                ("", "Oyunun kendi (4K)"),
                            ] {
                                changed |= ui.selectable_value(&mut self.s.output, v.to_string(), l).changed();
                            }
                        });
                },
            );
            let mut scale_on = self.s.render_scale >= 0.5;
            if toggle_row(
                ui,
                "İç ölçeği elle ayarla",
                "Kapalıyken oyunun 2/3'ü. Açıkken aşağıdaki ölçek kullanılır; 0.5 daha hızlı ama bulanık (VICTORY_RENDER_SCALE, Series X).",
                &mut scale_on,
            ) {
                self.s.render_scale = if scale_on { 0.67 } else { 0.0 };
                changed = true;
            }
            if scale_on {
                changed |= slider_row(ui, "İç ölçek", "VICTORY_RENDER_SCALE", &mut self.s.render_scale, 0.5..=1.0);
            }
            changed |= toggle_row(
                ui,
                "Sabit ortam ışığı",
                "Kare tahmini yerine sabit ışık: parlak kapılardan geçerken görüntü beyazlamaz (VICTORY_AMBIENT=constant:…).",
                &mut self.s.ambient_constant,
            );
            changed |= slider_row(ui, "Ortam ışığı", "VICTORY_AMBIENT", &mut self.s.ambient, 0.0..=2.0);
            changed |= slider_row(ui, "Hava ışığı", "VICTORY_AMBIENT_AIR", &mut self.s.ambient_air, 0.0..=3.0);
            changed |= toggle_row(
                ui,
                "Yansıma tahmini",
                "Işın izleme yerine tahmini yansımalar. Araçları yeşil ya da mor gösterebiliyor; kapalı önerilir (VICTORY_AMBIENT_SPECULAR).",
                &mut self.s.reflection_estimate,
            );
            changed |= toggle_row(
                ui,
                "Su ışığı",
                "Suyun derinlik ışığı. Bu kartta açık suda siyah bloklar bırakıyor ve karede ~15 ms yiyor; kapalıyken su daha koyu ve mavi (VICTORY_LEAVE_OUT).",
                &mut self.s.water_light,
            );
        });
        section(ui, t.sec_lod_adv, |ui| {
            note(
                ui,
                CYAN,
                "Oyunun kendi ayarlarına bayt kontrollü yama (sürüm 1.0.2.1): çizim çağrılarını %34–42 azaltarak 6 çekirdekli işlemciyi rahatlatır. 0 = oyunun varsayılanı.",
            );
            // 0.50 is the title's own scale (525 m): at or above it nothing changes.
            let mut lod_on = (0.05..0.5).contains(&self.s.lod_scale);
            if toggle_row(
                ui,
                "Görüş mesafesi (LOD ölçeği)",
                "Oyun varsayılanı 0.50 (525 m); 0.35 (382 m) önerilen, 0.25 en hızlı (VICTORY_LOD_SCALE).",
                &mut lod_on,
            ) {
                self.s.lod_scale = if lod_on { 0.35 } else { 0.0 };
                changed = true;
            }
            if lod_on {
                changed |= slider_row(ui, "LOD ölçeği", "VICTORY_LOD_SCALE (0.05 – 0.45; 0.50 oyunun kendisi)", &mut self.s.lod_scale, 0.05..=0.45);
            }
            // 1.0 is the title's own threshold, so anything at or under it culls nothing.
            let mut cull_on = self.s.small_cull > 1.0;
            if toggle_row(
                ui,
                "Uzak küçük nesneleri ele",
                "Uzaktaki küçük detayları çizmez. Oyunun kendi değeri 1.0; 2.0 dengeli (önerilen), 3.0 performans, 4.5 en hızlı (VICTORY_SMALL_CULL).",
                &mut cull_on,
            ) {
                self.s.small_cull = if cull_on { 2.0 } else { 0.0 };
                changed = true;
            }
            if cull_on {
                row(ui, "Eleme seviyesi", "Hazır seviyeler; aşağıdaki kaydırıcıyla ince ayar.", |ui| {
                    let mut level: u8 = match self.s.small_cull {
                        v if (v - 2.0).abs() < 0.05 => 1,
                        v if (v - 3.0).abs() < 0.05 => 2,
                        v if (v - 4.5).abs() < 0.05 => 3,
                        _ => 0,
                    };
                    ui.horizontal_wrapped(|ui| {
                        for (mine, label, value) in [(1u8, "Dengeli 2.0", 2.0f32), (2, "Performans 3.0", 3.0), (3, "En hızlı 4.5", 4.5)] {
                            if segmented(ui, &mut level, mine, label) {
                                self.s.small_cull = value;
                                changed = true;
                            }
                        }
                    });
                });
                changed |= slider_row(ui, "Küçük nesne eleme", "VICTORY_SMALL_CULL (1.5 – 12.0)", &mut self.s.small_cull, 1.5..=12.0);
            }
            changed |= slider_row(
                ui,
                "Araç LOD kaydırma",
                "0.0 = oyunun kendi; +0.5 önerilen, +1.0 performans, +3.5 en düşük araç detayı (VICTORY_VEHICLE_LOD_BIAS).",
                &mut self.s.vehicle_lod_bias,
                0.0..=4.0,
            );
            row(
                ui,
                "Gölge haritası boyutu",
                "Gölge atlası çözünürlüğü. 1280 px önerilen, 1024 px daha hızlı (VICTORY_LOW_SHADOWS).",
                |ui| {
                    let cur = if self.s.low_shadows.is_empty() { "Oyunun kendi" } else { self.s.low_shadows.as_str() };
                    egui::ComboBox::from_id_salt("low_shadows")
                        .selected_text(cur)
                        .show_ui(ui, |ui| {
                            for (v, l) in [
                                ("", "Oyunun kendi"),
                                ("1536", "1536 px (orta)"),
                                ("1280", "1280 px (önerilen)"),
                                ("1024", "1024 px (düşük)"),
                                ("768", "768 px (çok düşük)"),
                                ("512", "512 px (en düşük)"),
                            ] {
                                changed |= ui.selectable_value(&mut self.s.low_shadows, v.to_string(), l).changed();
                            }
                        });
                },
            );
            changed |= toggle_row(
                ui,
                "Düşük hacimsel sis / yansıma haritası",
                "256 px yerine 128 px / 7 mip kullanır (VICTORY_LOW_VOLUMETRIC=1).",
                &mut self.s.low_volumetric,
            );
            changed |= toggle_row(
                ui,
                "Ağaçları gizle (FPS artışı)",
                "Ağaç ve yaprak çizimlerini atlar (VICTORY_NO_TREES=1).",
                &mut self.s.no_trees,
            );
            changed |= toggle_row(
                ui,
                "Elektrik ve telefon tellerini gizle (FPS artışı)",
                "Tellerin çizimlerini atlar; ufka bakarken çizim sayısını düşürür (VICTORY_NO_CABLES=1).",
                &mut self.s.no_cables,
            );
            changed |= toggle_row(
                ui,
                "Çizim sayımı (ölçüm)",
                "Her 5 saniyede en çok çizilen gölgelendiricileri günlüğe yazar; neyin FPS düşürdüğünü bulmak için (VICTORY_DRAW_CENSUS=1).",
                &mut self.s.draw_census,
            );
            changed |= toggle_row(
                ui,
                "Gölgeleri kapat (FPS artışı)",
                "Gölge çizimlerini atlar, atlası 512 px ve tek kaskada düşürür (VICTORY_NO_SHADOWS=1).",
                &mut self.s.no_shadows,
            );
            changed |= toggle_row(
                ui,
                "Yansımaları kapat (FPS artışı)",
                "Ayna ikinci çizimlerini, yansıma GBuffer ve ekran-uzayı yansımalarını (SSR) atlar (VICTORY_NO_REFLECTIONS=1).",
                &mut self.s.no_reflections,
            );
            changed |= toggle_row(
                ui,
                "16 GB RAM tasarrufu (LITE)",
                "Gölge pencerelerini küçültür ve dokuları daha erken yükler; sahne geçişlerinde RAM kullanımını düşürür (VICTORY_WINDOW_KB=512, VICTORY_WINDOW_TAILS=1, VICTORY_EARLY_TEXTURES_MS=100).",
                &mut self.s.ram16,
            );
            changed |= toggle_row(
                ui,
                "Trafik ve uzak araç yükünü azalt",
                "Uzak trafik ışıklarını atlar, araç LOD kaydırma 0 ise onu +3.5 yapar (kaydırıcıda seçtiğin değer önceliklidir) ve alt sistem iterasyon bütçesini düşürür (VICTORY_ITER_TIER=0).",
                &mut self.s.low_traffic,
            );
            changed |= density_row(
                ui,
                "adv_veh_density",
                "Araç yoğunluğu",
                "Sokak ve park edilmiş araç sayısını ölçekler; işlemci yükünü azaltır (VICTORY_VEHICLE_DENSITY).",
                &mut self.s.vehicle_density,
            );
            changed |= density_row(
                ui,
                "adv_ped_density",
                "Yaya yoğunluğu",
                "Ortam ve senaryo yaya sayısını ölçekler; işlemci yükünü azaltır (VICTORY_PED_DENSITY).",
                &mut self.s.ped_density,
            );
            changed |= stream_pool_row(ui, "adv_stream_pool", &mut self.s.stream_pool_mb);
            changed |= world_dist_row(ui, "adv_world_dist", &mut self.s.world_dist_scale);
        });
        section(ui, "Başlatıcı", |ui| {
            let _ = self.launcher_behavior_toggles(ui);
        });
        }

        }
        self.mark_custom(changed);
    }

    fn tools_ui(&mut self, ui: &mut egui::Ui) {
        let t = i18n::strings(self.s.language);
        let mut changed = false;
        section(ui, t.sec_tools, |ui| {
            changed |= toggle_row(
                ui,
                "Teşhis derlemesi",
                "Launcher'ın yanındaki victory-diag.exe ile oynar: daha yavaş, hata bulmak için ayrıntılı kayıt ve işlemci profili.",
                &mut self.s.diag_build,
            );
            if self.s.diag_build && !self.s.emulator(&self.launcher_dir).ends_with("victory-diag.exe") {
                note(ui, WARN, "victory-diag.exe yok ya da victory.exe'den eski (FSR ve F1 menüsü yok): normal katman kullanılacak.");
            }
            changed |= count_row(
                ui,
                "Shader derleme işçileri",
                "\"Shader'ları derle\" için. Varsayılan: tüm çekirdekler.",
                &mut self.s.shader_jobs,
                0..=16,
            );
            changed |= count_row(
                ui,
                "Isıtma işlemleri",
                "\"Pipeline'ları ısıt\" için aynı anda çalışan işlem. Varsayılan: çekirdeklerin üçte ikisi.",
                &mut self.s.warm_jobs,
                0..=16,
            );
            row(ui, "Günlük seviyesi", "VICTORY_LOG", |ui| {
                egui::ComboBox::from_id_salt("log_level")
                    .selected_text(self.s.log_level.clone())
                    .show_ui(ui, |ui| {
                        for l in ["error", "warn", "info", "debug"] {
                            changed |= ui
                                .selectable_value(&mut self.s.log_level, l.to_string(), l)
                                .changed();
                        }
                    });
            });
            row(ui, "Önbellek klasörü", "VICTORY_CACHE_DIR · ilk çalıştırmada doldurulur", |ui| {
                changed |= ui
                    .add_sized([320.0, 28.0], egui::TextEdit::singleline(&mut self.s.cache_dir))
                    .changed();
            });
            row(ui, "Ek ortam değişkenleri", "ANAHTAR=DEĞER, ';' ile ayrılır; en son uygulanır (ör. teşhis anahtarları)", |ui| {
                changed |= ui
                    .add_sized([320.0, 28.0], egui::TextEdit::singleline(&mut self.s.extra_env).hint_text("VICTORY_PROFILE=…"))
                    .changed();
            });
        });

        self.mark_custom(changed);
        ui.add_space(8.0);
    }

    fn log_ui(&mut self, ui: &mut egui::Ui) {
        let t = i18n::strings(self.s.language);
        ui.horizontal(|ui| {
            if ui.button(t.clear).clicked() {
                self.log.clear();
            }
            if ui.button(t.copy).clicked() {
                let all: Vec<&str> = self.log.iter().map(|l| l.text.as_str()).collect();
                ui.ctx().copy_text(all.join("\n"));
            }
            ui.label(RichText::new(t.copy_hint).color(MUTED));
        });
        ui.add_space(6.0);
        egui::Frame::new()
            .fill(Color32::from_rgb(0x0A, 0x0C, 0x0F))
            .stroke(Stroke::new(1.0, BORDER))
            .corner_radius(CornerRadius::same(R))
            .inner_margin(Margin::same(10))
            .show(ui, |ui| {
                if self.log.is_empty() {
                    ui.label(RichText::new(t.no_output).color(MUTED));
                    return;
                }
                // Only the rows in view are laid out: with the emulator's
                // info lines a frame used to build all 5000 labels, on a
                // processor the game already keeps busy.
                let font = egui::FontId::monospace(12.5);
                let row = ui.fonts_mut(|f| f.row_height(&font));
                egui::ScrollArea::vertical()
                    .id_salt("log_scroll")
                    .auto_shrink([false, false])
                    .stick_to_bottom(true)
                    .show_rows(ui, row, self.log.len(), |ui, range| {
                        for l in self.log.range(range) {
                            let col = match l.stream {
                                Stream::Launcher => ACCENT,
                                _ if contains_ci(&l.text, "error") || contains_ci(&l.text, "panic") => ERR,
                                _ if contains_ci(&l.text, "warn") => WARN,
                                Stream::Err => Color32::from_rgb(0xC9, 0xCE, 0xD8),
                                Stream::Out => TEXT,
                            };
                            ui.add(
                                egui::Label::new(RichText::new(&l.text).font(font.clone()).color(col))
                                    .truncate(),
                            );
                        }
                    });
            });
    }
}


// ---- the in-game menu ------------------------------------------------------
impl App {
    /// The menu over the game (F1 in its window): live settings, settings for
    /// the next start, back to the game, start again, quit. A window of its
    /// own, always on top, in the middle of the screen.
    fn game_menu(&mut self, ctx: &egui::Context) {
        let t = i18n::strings(self.s.language);
        let monitor = ctx
            .input(|i| i.viewport().monitor_size)
            .filter(|m| m.x > 0.0 && m.y > 0.0)
            .unwrap_or(Vec2::new(1920.0, 1080.0));
        // As large as the screen allows (1180x900 at most), above the taskbar;
        // the body scrolls where it is still too small.
        let size = Vec2::new((monitor.x - 80.0).min(1180.0), (monitor.y - 120.0).min(900.0));
        let (backdrop, logo) = (self.backdrop.clone(), self.logo.clone());
        let id = egui::ViewportId::from_hash_of("victory-game-menu");
        let win_title = format!("{APP_TITLE} · Game Menu");
        let builder = egui::ViewportBuilder::default()
            .with_title(win_title.clone())
            .with_inner_size(size)
            .with_position(((monitor - size) * 0.5).to_pos2())
            .with_decorations(false)
            .with_resizable(false)
            .with_taskbar(false)
            .with_window_level(egui::WindowLevel::AlwaysOnTop);
        let (mut close, mut restart, mut quit) = (false, false, false);
        let playing = self.running.as_ref().is_some_and(|r| r.task == Task::Play);
        let restart_needed = self.restart_needed();
        ctx.show_viewport_immediate(id, builder, |ui, _class| {
            let vctx = ui.ctx().clone();
            // Taken to the front for its first frames (the game allowed it).
            self.menu_frames += 1;
            if self.menu_frames < 30 {
                vctx.send_viewport_cmd(egui::ViewportCommand::Focus);
                // (Windows keeps the game in front with eframe's focus alone: the
                // keys and the held cursor stayed the game's. The game allowed any
                // process the front when it sent F1.)
                if self.menu_frames % 5 == 1 {
                    bring_to_front(&win_title);
                }
                vctx.request_repaint();
            }
            if vctx.input(|i| i.viewport().close_requested() || i.key_pressed(egui::Key::Escape) || i.key_pressed(egui::Key::F1)) {
                close = true;
            }
            egui::CentralPanel::default()
                .frame(egui::Frame::new().fill(BG).stroke(Stroke::new(2.0, ACCENT)))
                .show(ui, |ui| {
                    let full = ui.max_rect();
                    let band_h = (full.width() * 0.17).clamp(140.0, 200.0);
                    let band = egui::Rect::from_min_size(full.min, Vec2::new(full.width(), band_h));
                    let p = ui.painter_at(band);
                    if let Some(tex) = &backdrop {
                        // The home page's beach: a band through its sun and
                        // skyline, its dark left under the logo.
                        let part = (band.height() / (band.width() / tex.aspect_ratio())).min(1.0);
                        let (v0, v1) = ((0.55 - part / 2.0).max(0.0), (0.55 + part / 2.0).min(1.0));
                        p.image(tex.id(), band, egui::Rect::from_min_max(egui::pos2(0.0, v0), egui::pos2(1.0, v1)), Color32::WHITE);
                        let fade = egui::Rect::from_min_max(band.min, egui::pos2(band.left() + band.width() * 0.5, band.bottom()));
                        hgradient(&p, fade, BG.gamma_multiply(0.85), Color32::TRANSPARENT);
                        if let Some(logo) = &logo {
                            let h = band.height() * 0.62;
                            let r = egui::Rect::from_min_size(
                                egui::pos2(band.left() + 22.0, band.center().y - h / 2.0),
                                Vec2::new(h * logo.aspect_ratio(), h),
                            );
                            p.image(logo.id(), r, egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)), Color32::WHITE);
                        }
                        let line = egui::Rect::from_min_max(egui::pos2(band.left(), band.bottom() - 2.0), band.right_bottom());
                        hgradient(&p, line, SUNSET, ACCENT);
                    } else {
                        sunset(&p, band);
                    }
                    // What this is and how to leave it, as a chip at the top right.
                    let title = p.layout_no_wrap(t.menu_chip.into(), head(15.0), TEXT);
                    let chip = egui::Rect::from_min_size(
                        egui::pos2(band.right() - title.size().x - 40.0, band.top() + 14.0),
                        Vec2::new(title.size().x + 24.0, 30.0),
                    );
                    p.rect_filled(chip, CornerRadius::same(15), Color32::from_rgba_unmultiplied(0x0B, 0x07, 0x20, 210));
                    p.rect_stroke(chip, CornerRadius::same(15), Stroke::new(1.0, ACCENT), egui::StrokeKind::Inside);
                    p.galley(egui::pos2(chip.left() + 12.0, chip.center().y - title.size().y / 2.0), title, TEXT);
                    ui.allocate_rect(band, egui::Sense::hover());
                    egui::ScrollArea::vertical().id_salt("menu_scroll").auto_shrink([false, false]).show(ui, |ui| {
                    egui::Frame::new().inner_margin(Margin::symmetric(22, 16)).show(ui, |ui| {
                        let mut changed = false;
                        // The left card narrower: the right one has rows of five choices.
                        let left_w = (ui.available_width() * 0.40).clamp(340.0, 440.0);
                        ui.horizontal_top(|ui| {
                            ui.vertical(|ui| {
                            ui.set_width(left_w);
                            feature_card(ui, t.menu_cam_title, t.menu_live_badge, CYAN, |ui| {
                                changed |= toggle_row(ui, t.keyboard_mouse, t.keyboard_mouse_hint, &mut self.s.keyboard);
                                changed |= toggle_row(ui, t.mouse_look, t.mouse_look_hint, &mut self.s.mouse_look);
                                changed |= slider_row(ui, t.mouse_sens, t.mouse_sens_hint, &mut self.s.mouse_sens, 0.25..=4.0);
                                changed |= toggle_row(ui, t.invert_y, t.invert_y_hint, &mut self.s.invert_y);
                                ui.label(RichText::new(t.priority_label).color(TEXT));
                                ui.horizontal_wrapped(|ui| {
                                    changed |= priority_picker(ui, &mut self.s, t);
                                });
                            });
                            });
                            ui.add_space(14.0);
                            ui.vertical(|ui| {
                            ui.set_width(ui.available_width());
                            feature_card(ui, t.menu_pic_title, t.menu_restart_badge, SUNSET, |ui| {
                                changed |= self.upscale_ui(ui, true);
                                changed |= slider_row(ui, t.ambient_label, t.ambient_hint, &mut self.s.ambient, 0.0..=2.0);
                            });
                            });
                        });
                        self.mark_custom(changed);
                        ui.add_space(8.0);
                        if restart_needed {
                            note(ui, SUNSET, t.menu_restart_note);
                        } else if !playing {
                            note(ui, MUTED, t.menu_not_running);
                        } else {
                            note(ui, MUTED, t.menu_live_note);
                        }
                        ui.add_space(10.0);
                        ui.horizontal(|ui| {
                            if play_button(ui, t.back_to_game, true, (ACCENT, SUNSET)).clicked() {
                                close = true;
                            }
                            ui.add_space(8.0);
                            let col = if restart_needed { SUNSET } else { CYAN };
                            if ui.add_enabled(playing, quiet(t.restart_game, col, 190.0)).clicked() {
                                restart = true;
                            }
                            if ui.add_enabled(playing, quiet(t.quit_game, ERR, 170.0)).clicked() {
                                quit = true;
                            }
                        });
                    });
                    });
                });
        });
        if close || restart || quit {
            self.menu_open = false;
            self.menu_frames = 0;
            // The launcher goes back down if it was down: the game is in front again.
            if ROOT_WAS_MINIMIZED.swap(false, std::sync::atomic::Ordering::Relaxed) {
                show_launcher(false);
            }
        }
        if restart {
            self.restart = true;
            self.stop();
        } else if quit {
            self.restart = false;
            self.stop();
        }
    }
}

// ---- widgets ---------------------------------------------------------------
fn head(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name(HEAD.into()))
}

fn display(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name(DISPLAY.into()))
}

fn script(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name(SCRIPT.into()))
}

/// Text laid out with `spacing` points between its letters.
fn tracked_galley(p: &egui::Painter, text: &str, font: FontId, color: Color32, spacing: f32) -> Arc<egui::Galley> {
    let mut job = egui::text::LayoutJob::default();
    job.append(
        text,
        0.0,
        egui::TextFormat { font_id: font, color, extra_letter_spacing: spacing, ..Default::default() },
    );
    p.layout_job(job)
}

/// "VI" bold, "Riptide" in pink script after it, from the baseline's left
/// end `at` (when the logo picture is missing).
fn wordmark(p: &egui::Painter, at: egui::Pos2) {
    let mut x = at.x;
    // (Segoe Script stands taller over its baseline: set lower to sit on it.)
    for (text, font, col, drop) in [
        ("VI", display(23.0), TEXT, 0.0),
        (" Riptide", script(23.0), ACCENT, 6.0),
    ] {
        let r = p.text(egui::pos2(x, at.y + drop), egui::Align2::LEFT_BOTTOM, text, font, col);
        x = r.right();
    }
}

/// A small upper-case heading of the sidebar.
fn group_label(ui: &mut egui::Ui, text: &str) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 30.0), egui::Sense::hover());
    let galley = tracked_galley(ui.painter(), &text.to_uppercase(), head(11.0), FAINT, 1.3);
    ui.painter().galley(egui::pos2(rect.left() + 22.0, rect.center().y - galley.size().y / 2.0), galley, FAINT);
}

/// A section of the settings in the sidebar: a tile behind the current one
/// and a pink bar at the window's edge.
fn side_item(ui: &mut egui::Ui, selected: bool, label: &str) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 40.0), egui::Sense::click());
    let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
    let p = ui.painter();
    let tile = egui::Rect::from_min_max(egui::pos2(rect.left() + 10.0, rect.top() + 2.0), egui::pos2(rect.right() - 10.0, rect.bottom() - 2.0));
    row_tile(ui, &resp, tile, selected);
    let sel = ui.ctx().animate_bool_with_time(resp.id.with("sel"), selected, 0.2);
    if sel > 0.0 {
        // The pink bar at the edge grows from the middle.
        let half = (rect.height() / 2.0 - 11.0) * sel;
        let bar = egui::Rect::from_min_max(egui::pos2(rect.left(), rect.center().y - half), egui::pos2(rect.left() + 3.0, rect.center().y + half));
        p.rect_filled(bar, CornerRadius { nw: 0, sw: 0, ne: 2, se: 2 }, ACCENT);
    }
    let (font, col) = if selected { (head(14.5), TEXT) } else { (FontId::proportional(14.5), TEXT.gamma_multiply(0.7)) };
    p.text(egui::pos2(rect.left() + 22.0, rect.center().y), egui::Align2::LEFT_CENTER, label, font, col);
    resp
}

/// The sidebar's search box: a rounded field with a magnifier, its edge
/// turning pink while it is typed into.
fn search_box(ui: &mut egui::Ui, text: &mut String, what: &str) {
    let width = ui.available_width() - 20.0;
    let (outer, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 38.0), egui::Sense::hover());
    let field = egui::Rect::from_center_size(outer.center(), Vec2::new(width, 38.0));
    let id = ui.scope_id().with("search_box");
    let focus = ui.ctx().animate_bool_with_time(id, ui.memory(|m| m.has_focus(ui.scope_id().with("search_edit"))), 0.15);
    let p = ui.painter();
    p.rect_filled(field, CornerRadius::same(R), CARD);
    p.rect_stroke(field, CornerRadius::same(R), Stroke::new(1.0, lerp(BORDER, ACCENT, focus)), egui::StrokeKind::Inside);
    // The magnifier: a ring and its handle.
    let c = egui::pos2(field.left() + 18.0, field.center().y - 1.0);
    let ink = Stroke::new(1.5, lerp(FAINT, TEXT, focus));
    p.circle_stroke(c, 5.0, ink);
    p.line_segment([c + Vec2::splat(3.6), c + Vec2::splat(7.5)], ink);
    let edit = egui::Rect::from_min_max(egui::pos2(field.left() + 36.0, field.top()), egui::pos2(field.right() - 10.0, field.bottom()));
    ui.put(
        edit,
        egui::TextEdit::singleline(text)
            .id(ui.scope_id().with("search_edit"))
            .frame(egui::Frame::NONE)
            .hint_text(RichText::new(format!("{what}…")).color(FAINT))
            .font(FontId::proportional(14.0))
            .align(egui::Align2::LEFT_CENTER),
    );
}

/// The tile behind a sidebar row: fades in under the pointer, and to the
/// selected shade when chosen.
fn row_tile(ui: &egui::Ui, resp: &egui::Response, tile: egui::Rect, selected: bool) {
    let hover = ui.ctx().animate_bool_with_time(resp.id.with("hover"), resp.hovered(), 0.12);
    let sel = ui.ctx().animate_bool_with_time(resp.id.with("tile"), selected, 0.2);
    let fill = lerp(lerp(PANEL, HOVER, hover), CARD_HI, sel);
    if fill != PANEL {
        ui.painter().rect_filled(tile, CornerRadius::same(R), fill);
    }
}

/// A profile in the sidebar's list: a lettered tile, its name and a line under it.
fn profile_row(ui: &mut egui::Ui, selected: bool, name: &str, sub: &str, tint: Color32) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 52.0), egui::Sense::click());
    let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
    let p = ui.painter();
    let tile = egui::Rect::from_min_max(egui::pos2(rect.left() + 10.0, rect.top() + 4.0), egui::pos2(rect.right() - 10.0, rect.bottom() - 4.0));
    row_tile(ui, &resp, tile, selected);
    let avatar = egui::Rect::from_min_size(egui::pos2(rect.left() + 22.0, rect.center().y - 16.0), Vec2::splat(32.0));
    p.rect_filled(avatar, CornerRadius::same(R), tint.gamma_multiply(0.22));
    p.rect_stroke(avatar, CornerRadius::same(R), Stroke::new(1.0, tint.gamma_multiply(0.7)), egui::StrokeKind::Inside);
    let initial: String = name.chars().next().map(|c| c.to_uppercase().collect()).unwrap_or_default();
    p.text(avatar.center(), egui::Align2::CENTER_CENTER, initial, display(15.0), tint);
    let x = avatar.right() + 12.0;
    let max_w = rect.right() - 18.0 - x;
    let name_g = p.layout(name.to_string(), head(14.5), TEXT, f32::INFINITY);
    let name_g = if name_g.size().x > max_w {
        let mut job = egui::text::LayoutJob::simple_singleline(name.to_string(), head(14.5), TEXT);
        job.wrap = egui::text::TextWrapping::truncate_at_width(max_w);
        p.layout_job(job)
    } else {
        name_g
    };
    p.galley(egui::pos2(x, rect.center().y - 17.0), name_g, TEXT);
    let sub_col = if selected { CYAN } else { FAINT };
    p.text(egui::pos2(x, rect.center().y + 3.0), egui::Align2::LEFT_TOP, sub, FontId::proportional(11.0), sub_col);
    resp
}

/// A boxed card with a title.
fn card(ui: &mut egui::Ui, title: &str, body: impl FnOnce(&mut egui::Ui)) {
    egui::Frame::new()
        .fill(CARD)
        .stroke(Stroke::new(1.0, BORDER))
        .corner_radius(CornerRadius::same(10))
        .inner_margin(Margin::same(18))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(RichText::new(title).font(head(16.0)).color(TEXT));
            ui.add_space(10.0);
            body(ui);
        });
}

/// A group of settings: a title over rows divided by lines, no box.
fn section(ui: &mut egui::Ui, title: &str, body: impl FnOnce(&mut egui::Ui)) {
    ui.label(RichText::new(title).font(head(17.0)).color(TEXT));
    ui.add_space(8.0);
    divider(ui);
    body(ui);
    ui.add_space(30.0);
}

fn divider(ui: &mut egui::Ui) {
    let (r, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 1.0), egui::Sense::hover());
    ui.painter().rect_filled(r, CornerRadius::ZERO, BORDER);
}

/// A boxed card for a feature, its title with a tag.
fn feature_card(ui: &mut egui::Ui, title: &str, badge: &str, col: Color32, body: impl FnOnce(&mut egui::Ui)) {
    egui::Frame::new()
        .fill(CARD)
        .stroke(Stroke::new(1.0, BORDER))
        .corner_radius(CornerRadius::same(10))
        .inner_margin(Margin::same(18))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.label(RichText::new(title).font(head(16.0)).color(TEXT));
                badge_chip(ui, badge, col);
            });
            ui.add_space(10.0);
            body(ui);
        });
}

/// A small outlined upper-case tag.
fn badge_chip(ui: &mut egui::Ui, text: &str, col: Color32) {
    egui::Frame::new()
        .stroke(Stroke::new(1.0, col.gamma_multiply(0.8)))
        .corner_radius(CornerRadius::same(4))
        .inner_margin(Margin::symmetric(6, 1))
        .show(ui, |ui| {
            ui.label(RichText::new(text.to_uppercase()).font(display(10.0)).color(col));
        });
}

fn bullet(ui: &mut egui::Ui, title: &str, text: &str) {
    ui.horizontal(|ui| {
        let (rect, _) = ui.allocate_exact_size(Vec2::new(14.0, 18.0), egui::Sense::hover());
        ui.painter().circle_filled(rect.center(), 3.0, ACCENT);
        ui.vertical(|ui| {
            ui.label(RichText::new(title).font(head(14.0)).color(TEXT));
            ui.add(egui::Label::new(RichText::new(text).size(13.0).color(MUTED)).wrap());
        });
    });
    ui.add_space(4.0);
}

/// A page's heading and the line under it.
fn page_title(ui: &mut egui::Ui, title: &str, blurb: &str) {
    ui.label(RichText::new(title).font(display(22.0)).color(TEXT));
    ui.add_space(2.0);
    ui.label(RichText::new(blurb).size(13.5).color(MUTED));
    ui.add_space(26.0);
}

/// The main action: a flat rounded button in `col`, its words upper-case.
fn pink_button(ui: &mut egui::Ui, label: &str, enabled: bool, size: Vec2, col: Color32) -> egui::Response {
    let sense = if enabled { egui::Sense::click() } else { egui::Sense::hover() };
    let (rect, resp) = ui.allocate_exact_size(size, sense);
    let resp = if enabled { resp.on_hover_cursor(egui::CursorIcon::PointingHand) } else { resp };
    let hot = ui.ctx().animate_bool_responsive(resp.id, enabled && resp.hovered());
    let rect = if resp.is_pointer_button_down_on() { rect.translate(Vec2::new(0.0, 1.0)) } else { rect };
    let p = ui.painter();
    if enabled {
        // A soft glow that grows under the pointer.
        for (grow, alpha) in [(10.0, 0.05), (6.0, 0.08), (3.0, 0.12)] {
            let a = alpha * (0.35 + 0.65 * hot);
            p.rect_filled(rect.expand(grow * (0.6 + 0.4 * hot)), CornerRadius::same(R + grow as u8), col.gamma_multiply(a));
        }
    }
    let fill = if enabled { lerp(col, Color32::WHITE, 0.12 * hot) } else { lerp(CARD_HI, col, 0.25) };
    p.rect_filled(rect, CornerRadius::same(R), fill);
    let text_col = if enabled { ON_ACCENT } else { MUTED };
    let galley = tracked_galley(p, label, display((size.y * 0.36).clamp(13.0, 17.0)), text_col, 1.4);
    p.galley(rect.center() - galley.size() / 2.0, galley, text_col);
    resp
}

/// The in-game menu's big action (kept for its call): a pink button.
fn play_button(ui: &mut egui::Ui, label: &str, enabled: bool, (from, _to): (Color32, Color32)) -> egui::Response {
    pink_button(ui, &label.to_uppercase(), enabled, Vec2::new(220.0, 46.0), from)
}

/// A secondary button: a dark fill, red words for the dangerous ones.
fn quiet(label: &str, col: Color32, width: f32) -> egui::Button<'static> {
    let text = if col == ERR { ERR } else { TEXT };
    egui::Button::new(RichText::new(label).font(head(14.0)).color(text))
        .fill(CARD_HI)
        .stroke(Stroke::new(1.0, if col == ERR { ERR.gamma_multiply(0.5) } else { BORDER }))
        .corner_radius(CornerRadius::same(R))
        .min_size(Vec2::new(width, 36.0))
}

fn quiet_button(ui: &mut egui::Ui, label: &str, col: Color32, width: f32) -> egui::Response {
    ui.add(quiet(label, col, width)).on_hover_cursor(egui::CursorIcon::PointingHand)
}

fn kv(ui: &mut egui::Ui, k: &str, v: &str) {
    ui.horizontal(|ui| {
        ui.add_sized([96.0, 18.0], egui::Label::new(RichText::new(k).color(MUTED)));
        ui.add(egui::Label::new(RichText::new(if v.is_empty() { "—" } else { v }).color(TEXT)).wrap());
    });
}

fn note(ui: &mut egui::Ui, col: Color32, text: &str) {
    ui.add(egui::Label::new(RichText::new(text).size(13.0).color(col)).wrap());
}

/// A setting: its name and what it does at the left, the control at the
/// right, a line under it.
fn row(ui: &mut egui::Ui, title: &str, hint: &str, control: impl FnOnce(&mut egui::Ui)) {
    ui.add_space(14.0);
    ui.horizontal(|ui| {
        let avail = ui.available_width();
        let w = (avail - 320.0).max(avail * 0.42);
        ui.vertical(|ui| {
            ui.set_width(w);
            ui.label(RichText::new(title).font(head(14.5)).color(TEXT));
            ui.add(egui::Label::new(RichText::new(hint).size(13.0).color(MUTED)).wrap());
        });
        ui.with_layout(Layout::right_to_left(Align::Center), control);
    });
    ui.add_space(14.0);
    divider(ui);
}

fn toggle_row(ui: &mut egui::Ui, title: &str, hint: &str, v: &mut bool) -> bool {
    let mut changed = false;
    row(ui, title, hint, |ui| changed = toggle(ui, v).changed());
    changed
}

fn stream_pool_row(ui: &mut egui::Ui, id: &str, value: &mut u32) -> bool {
    let mut changed = false;
    let label = match *value {
        3072 => "3072 MB",
        2560 => "2560 MB",
        2048 => "2048 MB (önerilen)",
        1536 => "1536 MB (en düşük)",
        _ => "Oyunun kendi (3977 MB)",
    };
    row(
        ui,
        "Streaming bellek havuzu (RAM)",
        "Fiziksel streaming havuzunu küçülterek 16 GB RAM üzerindeki baskıyı azaltır (VICTORY_STREAM_POOL_MB).",
        |ui| {
            egui::ComboBox::from_id_salt(id)
                .selected_text(label)
                .show_ui(ui, |ui| {
                    for (v, l) in [
                        (0u32, "Oyunun kendi (3977 MB)"),
                        (3072, "3072 MB"),
                        (2560, "2560 MB"),
                        (2048, "2048 MB (önerilen)"),
                        (1536, "1536 MB (en düşük)"),
                    ] {
                        changed |= ui.selectable_value(value, v, l).changed();
                    }
                });
        },
    );
    changed
}

fn world_dist_row(ui: &mut egui::Ui, id: &str, value: &mut f32) -> bool {
    let mut changed = false;
    let cur = (*value * 100.0).round() as i32;
    let label = match cur {
        75 => "%75",
        60 => "%60",
        50 => "%50 (önerilen)",
        35 => "%35 (en hızlı)",
        _ => "Oyunun kendi (%100)",
    };
    row(
        ui,
        "Dünya LOD mesafesi (CPU)",
        "Uzak bina/obje çizim eşiğini kısaltarak CPU draw-call yükünü düşürür (VICTORY_WORLD_DIST_SCALE).",
        |ui| {
            egui::ComboBox::from_id_salt(id)
                .selected_text(label)
                .show_ui(ui, |ui| {
                    for (v, l) in [
                        (0.0f32, "Oyunun kendi (%100)"),
                        (0.75, "%75"),
                        (0.60, "%60"),
                        (0.50, "%50 (önerilen)"),
                        (0.35, "%35 (en hızlı)"),
                    ] {
                        changed |= ui.selectable_value(value, v, l).changed();
                    }
                });
        },
    );
    changed
}

fn count_row(
    ui: &mut egui::Ui,
    title: &str,
    hint: &str,
    v: &mut u32,
    range: std::ops::RangeInclusive<u32>,
) -> bool {
    let mut changed = false;
    let allows_default = *range.start() == 0;
    row(ui, title, hint, |ui| {
        let r = ui.add(
            egui::DragValue::new(v)
                .range(range)
                .speed(0.1)
                .custom_formatter(move |n, _| {
                    if allows_default && n == 0.0 {
                        "varsayılan".into()
                    } else {
                        format!("{n}")
                    }
                }),
        );
        changed = r.changed();
    });
    changed
}

fn slider_row(
    ui: &mut egui::Ui,
    title: &str,
    hint: &str,
    v: &mut f32,
    range: std::ops::RangeInclusive<f32>,
) -> bool {
    let mut changed = false;
    row(ui, title, hint, |ui| {
        changed = ui.add(egui::Slider::new(v, range).step_by(0.025)).changed();
    });
    changed
}

/// A switch: pink when on.
fn toggle(ui: &mut egui::Ui, on: &mut bool) -> egui::Response {
    let size = Vec2::new(40.0, 22.0);
    let (rect, mut resp) = ui.allocate_exact_size(size, egui::Sense::click());
    if resp.clicked() {
        *on = !*on;
        resp.mark_changed();
    }
    let t = ui.ctx().animate_bool_responsive(resp.id, *on);
    let p = ui.painter();
    let hot = ui.ctx().animate_bool_with_time(resp.id.with("hot"), resp.hovered(), 0.12);
    p.rect_filled(rect, CornerRadius::same(11), lerp(lerp(EDGE, MUTED.gamma_multiply(0.6), hot * 0.4), ACCENT, t));
    let x = egui::lerp(rect.left() + 11.0..=rect.right() - 11.0, t);
    p.circle_filled(egui::pos2(x, rect.center().y), 8.0, Color32::WHITE);
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// "NVIDIA GeForce RTX 3060" as "RTX 3060".
fn short_gpu(name: &str) -> String {
    let mut s = name.trim();
    for prefix in ["NVIDIA ", "GeForce ", "AMD ", "Radeon ", "Intel(R) ", "Intel "] {
        s = s.strip_prefix(prefix).unwrap_or(s);
    }
    if s.is_empty() { "—".into() } else { s.to_string() }
}

/// ASCII case-insensitive substring test without allocating.
fn contains_ci(hay: &str, needle: &str) -> bool {
    hay.as_bytes()
        .windows(needle.len())
        .any(|w| w.eq_ignore_ascii_case(needle.as_bytes()))
}

fn lerp(a: Color32, b: Color32, t: f32) -> Color32 {
    let f = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t) as u8;
    Color32::from_rgb(f(a.r(), b.r()), f(a.g(), b.g()), f(a.b(), b.b()))
}


// ---- painting ----------------------------------------------------------------
/// Colours from top to bottom of `rect` through `stops` (0..1).
fn vgradient(p: &egui::Painter, rect: egui::Rect, stops: &[(f32, Color32)]) {
    let mut m = egui::Mesh::default();
    for w in stops.windows(2) {
        let (t0, c0) = w[0];
        let (t1, c1) = w[1];
        let y0 = egui::lerp(rect.top()..=rect.bottom(), t0);
        let y1 = egui::lerp(rect.top()..=rect.bottom(), t1);
        let i = m.vertices.len() as u32;
        m.colored_vertex(egui::pos2(rect.left(), y0), c0);
        m.colored_vertex(egui::pos2(rect.right(), y0), c0);
        m.colored_vertex(egui::pos2(rect.right(), y1), c1);
        m.colored_vertex(egui::pos2(rect.left(), y1), c1);
        m.add_triangle(i, i + 1, i + 2);
        m.add_triangle(i, i + 2, i + 3);
    }
    p.add(egui::Shape::mesh(m));
}

fn hgradient(p: &egui::Painter, rect: egui::Rect, from: Color32, to: Color32) {
    let mut m = egui::Mesh::default();
    m.colored_vertex(rect.left_top(), from);
    m.colored_vertex(rect.right_top(), to);
    m.colored_vertex(rect.right_bottom(), to);
    m.colored_vertex(rect.left_bottom(), from);
    m.add_triangle(0, 1, 2);
    m.add_triangle(0, 2, 3);
    p.add(egui::Shape::mesh(m));
}

/// The sunset over the sea: sky, a striped sun, a glowing grid on the water,
/// palms.
fn sunset(p: &egui::Painter, rect: egui::Rect) {
    let horizon = rect.top() + rect.height() * 0.72;
    let sky = egui::Rect::from_min_max(rect.min, egui::pos2(rect.right(), horizon));
    vgradient(
        p,
        sky,
        &[
            (0.0, Color32::from_rgb(0x12, 0x07, 0x2E)),
            (0.45, Color32::from_rgb(0x46, 0x12, 0x6A)),
            (0.8, Color32::from_rgb(0xC2, 0x2E, 0x8C)),
            (1.0, Color32::from_rgb(0xFF, 0x7A, 0x6B)),
        ],
    );
    let r = (rect.height() * 0.56).min(74.0);
    let sun_c = egui::pos2(rect.right() - 210.0, horizon - r * 0.15);
    let bands = 110;
    for i in 0..bands {
        let t0 = i as f32 / bands as f32;
        let t1 = (i + 1) as f32 / bands as f32;
        let y0 = sun_c.y - r + 2.0 * r * t0;
        if y0 > horizon {
            break;
        }
        let y1 = sun_c.y - r + 2.0 * r * t1;
        // The 80s stripes: gaps from a third of the way down, widening
        // toward the sea.
        let s = t0 - 0.36;
        if s > 0.0 && (s * 9.0).fract() < 0.10 + s * 1.6 {
            continue;
        }
        let dy = ((y0 + y1) * 0.5 - sun_c.y).abs().min(r);
        let half = (r * r - dy * dy).sqrt();
        p.rect_filled(
            egui::Rect::from_min_max(egui::pos2(sun_c.x - half, y0), egui::pos2(sun_c.x + half, y1.min(horizon))),
            CornerRadius::ZERO,
            lerp(SUNSET, ACCENT, t0),
        );
    }
    let sea = egui::Rect::from_min_max(egui::pos2(rect.left(), horizon), rect.max);
    vgradient(p, sea, &[(0.0, Color32::from_rgb(0x2A, 0x0B, 0x4A)), (1.0, BG)]);
    let grid = Color32::from_rgba_unmultiplied(0x36, 0xE4, 0xF5, 70);
    for k in 1..6 {
        let t = (k as f32 / 6.0).powf(1.8);
        let y = horizon + (rect.bottom() - horizon) * t;
        p.line_segment([egui::pos2(rect.left(), y), egui::pos2(rect.right(), y)], Stroke::new(1.0, grid));
    }
    let vanish = egui::pos2(sun_c.x, horizon);
    for k in -16..=16 {
        let x = vanish.x + k as f32 * 70.0;
        p.line_segment([vanish, egui::pos2(x + (x - vanish.x) * 3.0, rect.bottom())], Stroke::new(1.0, grid));
    }
    p.line_segment(
        [egui::pos2(rect.left(), horizon), egui::pos2(rect.right(), horizon)],
        Stroke::new(1.5, Color32::from_rgba_unmultiplied(0xFF, 0x9A, 0x3C, 160)),
    );
    let h = (horizon - rect.top()) * 0.95;
    palm(p, egui::pos2(rect.right() - 380.0, horizon), h, -0.10);
    palm(p, egui::pos2(rect.right() - 342.0, horizon), h * 0.74, 0.12);
    palm(p, egui::pos2(rect.right() - 58.0, horizon), h * 0.85, -0.05);
}

/// A palm's silhouette: a bent trunk and drooping fronds.
fn palm(p: &egui::Painter, base: egui::Pos2, height: f32, lean: f32) {
    let ink = Color32::from_rgb(0x1A, 0x06, 0x2E);
    let n = 10;
    let mut prev = base;
    let mut top = base;
    for i in 1..=n {
        let t = i as f32 / n as f32;
        let pt = egui::pos2(base.x + lean * height * t * t * 2.2, base.y - height * t);
        p.line_segment([prev, pt], Stroke::new(egui::lerp(5.0..=2.5, t), ink));
        prev = pt;
        top = pt;
    }
    for (angle, len) in [(-2.7f32, 0.55f32), (-2.2, 0.62), (-1.6, 0.42), (-1.0, 0.6), (-0.5, 0.55), (0.1, 0.45), (-3.1, 0.4)] {
        let len = len * height * 0.62;
        let mut prev = top;
        for i in 1..=8 {
            let t = i as f32 / 8.0;
            // Out along the angle, then drooping.
            let pt = egui::pos2(top.x + angle.cos() * len * t, top.y + angle.sin() * len * t + len * 0.55 * t * t);
            p.line_segment([prev, pt], Stroke::new(egui::lerp(3.0..=1.0, t), ink));
            prev = pt;
        }
    }
}

fn apply_fonts(ctx: &egui::Context, include_cjk: bool) {
    // Segoe UI for text, its Semibold for headings, its Bold for titles, Segoe
    // Script for the wordmark; optionally Windows' CJK fonts as fallbacks.
    let mut fonts = FontDefinitions::default();
    for (name, file) in [("segoe", "segoeui.ttf"), ("semibold", "seguisb.ttf"), ("bold", "segoeuib.ttf"), ("script", "segoesc.ttf")] {
        if let Ok(bytes) = std::fs::read(format!("C:\\Windows\\Fonts\\{file}")) {
            fonts.font_data.insert(name.into(), Arc::new(FontData::from_owned(bytes)));
        }
    }
    if fonts.font_data.contains_key("segoe") {
        fonts.families.entry(FontFamily::Proportional).or_default().insert(0, "segoe".into());
    }
    if include_cjk {
        for (idx, file) in ["msyh.ttc", "YuGothR.ttc", "meiryo.ttc", "simhei.ttf", "msgothic.ttc"].iter().enumerate() {
            if let Ok(bytes) = std::fs::read(format!("C:\\Windows\\Fonts\\{file}")) {
                let key = format!("cjk_{idx}");
                fonts.font_data.insert(key.clone(), Arc::new(FontData::from_owned(bytes)));
                fonts.families.entry(FontFamily::Proportional).or_default().push(key);
            }
        }
    }
    // Every named family exists, the text face behind its own.
    let text = fonts.families.get(&FontFamily::Proportional).cloned().unwrap_or_default();
    for (family, face) in [(HEAD, "semibold"), (DISPLAY, "bold"), (SCRIPT, "script")] {
        let mut list: Vec<String> = Vec::new();
        if fonts.font_data.contains_key(face) {
            list.push(face.into());
        }
        list.extend(text.iter().cloned());
        fonts.families.insert(FontFamily::Name(family.into()), list);
    }
    ctx.set_fonts(fonts);
}

fn setup_style(ctx: &egui::Context, include_cjk: bool) {
    apply_fonts(ctx, include_cjk);

    let mut v = egui::Visuals::dark();
    let hover = Color32::from_rgb(0x26, 0x26, 0x2D);
    let edge = EDGE;
    v.panel_fill = BG;
    v.window_fill = CARD;
    v.window_stroke = Stroke::new(1.0, BORDER);
    v.window_corner_radius = CornerRadius::same(10);
    v.menu_corner_radius = CornerRadius::same(R);
    v.extreme_bg_color = Color32::from_rgb(0x09, 0x09, 0x0C);
    v.faint_bg_color = CARD;
    v.override_text_color = Some(TEXT);
    v.selection.bg_fill = ACCENT_DIM;
    v.selection.stroke = Stroke::new(1.0, ACCENT);
    v.hyperlink_color = CYAN;
    for w in [&mut v.widgets.noninteractive, &mut v.widgets.inactive, &mut v.widgets.hovered, &mut v.widgets.active, &mut v.widgets.open] {
        w.corner_radius = CornerRadius::same(R);
    }
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0, BORDER);
    v.widgets.inactive.bg_fill = CARD_HI;
    v.widgets.inactive.weak_bg_fill = CARD_HI;
    v.widgets.inactive.bg_stroke = Stroke::new(1.0, BORDER);
    v.widgets.hovered.bg_fill = hover;
    v.widgets.hovered.weak_bg_fill = hover;
    v.widgets.hovered.bg_stroke = Stroke::new(1.0, edge);
    v.widgets.active.bg_fill = ACCENT_DIM;
    v.widgets.active.weak_bg_fill = ACCENT_DIM;
    v.widgets.active.bg_stroke = Stroke::new(1.0, ACCENT);
    v.widgets.open.bg_fill = hover;
    v.widgets.open.weak_bg_fill = hover;
    v.widgets.open.bg_stroke = Stroke::new(1.0, edge);
    v.slider_trailing_fill = true;
    ctx.set_visuals(v);

    ctx.global_style_mut(|s| {
        s.spacing.item_spacing = Vec2::new(8.0, 6.0);
        s.spacing.button_padding = Vec2::new(12.0, 6.0);
        s.spacing.interact_size.y = 30.0;
        s.spacing.slider_width = 160.0;
        s.text_styles.insert(egui::TextStyle::Body, FontId::proportional(14.5));
        s.text_styles.insert(egui::TextStyle::Button, FontId::proportional(14.5));
    });
}

/// One choice of several; whether it was picked now.
fn segmented<T: PartialEq + Copy>(ui: &mut egui::Ui, v: &mut T, mine: T, label: &str) -> bool {
    let sel = *v == mine;
    let b = egui::Button::new(RichText::new(label).font(head(14.0)).color(if sel { TEXT } else { MUTED }))
        .fill(if sel { ACCENT_DIM } else { Color32::TRANSPARENT })
        .stroke(Stroke::new(if sel { 1.5 } else { 1.0 }, if sel { ACCENT } else { BORDER }))
        .corner_radius(CornerRadius::same(R))
        .min_size(Vec2::new(88.0, 34.0))
        .wrap_mode(egui::TextWrapMode::Extend);
    let picked = ui.add(b).on_hover_cursor(egui::CursorIcon::PointingHand).clicked() && !sel;
    if picked {
        *v = mine;
    }
    picked
}

/// A choice of two in the sidebar's foot.
fn compact_mode_pill(ui: &mut egui::Ui, label: &str, selected: bool, width: f32) -> egui::Response {
    let b = egui::Button::new(RichText::new(label).font(head(13.0)).color(if selected { TEXT } else { MUTED }))
        .fill(if selected { CARD_HI } else { Color32::TRANSPARENT })
        .stroke(Stroke::new(1.0, if selected { EDGE } else { BORDER }))
        .corner_radius(CornerRadius::same(R))
        .min_size(Vec2::new(width, 28.0));
    ui.add(b).on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// Normal, above normal or high priority (two switches of the settings).
fn priority_picker(ui: &mut egui::Ui, s: &mut Settings, t: &Strings) -> bool {
    #[derive(Clone, Copy, PartialEq)]
    enum P {
        Normal,
        Above,
        High,
    }
    let mut p = if s.high_priority {
        P::High
    } else if s.above_normal_priority {
        P::Above
    } else {
        P::Normal
    };
    let mut changed = false;
    changed |= segmented(ui, &mut p, P::Normal, t.prio_normal);
    changed |= segmented(ui, &mut p, P::Above, t.prio_above);
    changed |= segmented(ui, &mut p, P::High, t.prio_high);
    if changed {
        s.above_normal_priority = p != P::Normal;
        s.high_priority = p == P::High;
    }
    changed
}

/// Sets the running game's priority class at once (Windows' SetPriorityClass).
fn set_priority(child: &std::process::Child, s: &Settings) {
    use std::os::windows::io::AsRawHandle;
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn SetPriorityClass(process: *mut std::ffi::c_void, class: u32) -> i32;
    }
    const NORMAL: u32 = 0x20;
    const ABOVE_NORMAL: u32 = 0x8000;
    const HIGH: u32 = 0x80;
    let class = if s.high_priority {
        HIGH
    } else if s.above_normal_priority {
        ABOVE_NORMAL
    } else {
        NORMAL
    };
    // SAFETY: the handle of a process we started and still hold.
    unsafe { SetPriorityClass(child.as_raw_handle(), class) };
}

/// What a process's exit code says, for the status line.
fn exit_reason(code: u32) -> &'static str {
    match code {
        0xC000_0005 => " — access violation (crash)",
        0xC000_0409 => " — stack buffer / fastfail",
        0xC000_00FD => " — stack overflow",
        0xC000_0017 | 0xC000_009A => " — out of memory",
        _ => "",
    }
}

/// The windowless copy (`--reopen-after <pid>`): waits for the game to end,
/// then opens the launcher again with the game's exit code, unless a
/// launcher window is already open.
fn reopen_after(pid: u32) {
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn OpenProcess(access: u32, inherit: i32, pid: u32) -> *mut std::ffi::c_void;
        fn WaitForSingleObject(handle: *mut std::ffi::c_void, ms: u32) -> u32;
        fn GetExitCodeProcess(handle: *mut std::ffi::c_void, code: *mut u32) -> i32;
        fn CloseHandle(handle: *mut std::ffi::c_void) -> i32;
    }
    #[link(name = "user32")]
    unsafe extern "system" {
        fn FindWindowW(class: *const u16, title: *const u16) -> *mut std::ffi::c_void;
    }
    const SYNCHRONIZE: u32 = 0x0010_0000;
    const PROCESS_QUERY_LIMITED_INFORMATION: u32 = 0x1000;
    const INFINITE: u32 = u32::MAX;
    // SAFETY: plain calls; the handle is ours until closed here.
    let code = unsafe {
        let h = OpenProcess(SYNCHRONIZE | PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if h.is_null() {
            // (Already gone: nothing to wait for, no code to tell.)
            None
        } else {
            WaitForSingleObject(h, INFINITE);
            let mut code = 0u32;
            let ok = GetExitCodeProcess(h, &mut code) != 0;
            CloseHandle(h);
            ok.then_some(code)
        }
    };
    let title: Vec<u16> = APP_TITLE.encode_utf16().chain([0]).collect();
    // SAFETY: a NUL-terminated title.
    if !unsafe { FindWindowW(std::ptr::null(), title.as_ptr()) }.is_null() {
        return;
    }
    let Ok(me) = std::env::current_exe() else { return };
    let mut cmd = std::process::Command::new(&me);
    if let Some(code) = code {
        cmd.args([GAME_EXITED, &code.to_string()]);
    }
    if let Some(dir) = me.parent() {
        cmd.current_dir(dir);
    }
    let _ = cmd.spawn();
}

/// Brings the launcher's own window up (restored, in front) or down
/// (minimized) through Windows: found by its title.
fn show_launcher(up: bool) {
    #[link(name = "user32")]
    unsafe extern "system" {
        fn FindWindowW(class: *const u16, title: *const u16) -> *mut std::ffi::c_void;
        fn ShowWindow(window: *mut std::ffi::c_void, how: i32) -> i32;
        fn SetForegroundWindow(window: *mut std::ffi::c_void) -> i32;
    }
    const SW_MINIMIZE: i32 = 6;
    const SW_RESTORE: i32 = 9;
    let title: Vec<u16> = APP_TITLE.encode_utf16().chain([0]).collect();
    // SAFETY: a NUL-terminated title; the handle is used at once.
    unsafe {
        let window = FindWindowW(std::ptr::null(), title.as_ptr());
        if window.is_null() {
            return;
        }
        ShowWindow(window, if up { SW_RESTORE } else { SW_MINIMIZE });
        if up {
            SetForegroundWindow(window);
        }
    }
}

/// The launcher was minimized when F1 brought it up for the menu (it goes
/// down again when the menu closes).
static ROOT_WAS_MINIMIZED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// F1 came from the game (on the thread reading its output, which runs while
/// the launcher's own frames stop because it is minimized): the launcher
/// comes up, so that its frames run and the menu can show.
pub fn f1_arrived() {
    #[link(name = "user32")]
    unsafe extern "system" {
        fn FindWindowW(class: *const u16, title: *const u16) -> *mut std::ffi::c_void;
        fn IsIconic(window: *mut std::ffi::c_void) -> i32;
    }
    let title: Vec<u16> = APP_TITLE.encode_utf16().chain([0]).collect();
    // SAFETY: a NUL-terminated title; the handle is used at once.
    let minimized = unsafe {
        let window = FindWindowW(std::ptr::null(), title.as_ptr());
        !window.is_null() && IsIconic(window) != 0
    };
    if minimized {
        ROOT_WAS_MINIMIZED.store(true, std::sync::atomic::Ordering::Relaxed);
        show_launcher(true);
    }
}

/// Puts the window with this title in front, with the keyboard (Windows'
/// SetForegroundWindow, which the game allowed when it sent F1).
fn bring_to_front(title: &str) {
    #[link(name = "user32")]
    unsafe extern "system" {
        fn FindWindowW(class: *const u16, title: *const u16) -> *mut std::ffi::c_void;
        fn ShowWindow(window: *mut std::ffi::c_void, how: i32) -> i32;
        fn BringWindowToTop(window: *mut std::ffi::c_void) -> i32;
        fn SetForegroundWindow(window: *mut std::ffi::c_void) -> i32;
        fn SetFocus(window: *mut std::ffi::c_void) -> *mut std::ffi::c_void;
        fn ClipCursor(rect: *const std::ffi::c_void) -> i32;
        fn GetForegroundWindow() -> *mut std::ffi::c_void;
        fn GetWindowThreadProcessId(window: *mut std::ffi::c_void, process: *mut u32) -> u32;
        fn AttachThreadInput(attach: u32, to: u32, on: i32) -> i32;
    }
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetCurrentThreadId() -> u32;
    }
    const SW_SHOW: i32 = 5;
    let title: Vec<u16> = title.encode_utf16().chain([0]).collect();
    // SAFETY: a NUL-terminated title; the handle is used at once.
    unsafe {
        let window = FindWindowW(std::ptr::null(), title.as_ptr());
        if window.is_null() {
            return;
        }
        // Windows lets the thread that shares the front window's input take the
        // front: joined to the game's input for the hand-over.
        let front = GetForegroundWindow();
        let theirs = if front.is_null() { 0 } else { GetWindowThreadProcessId(front, std::ptr::null_mut()) };
        let ours = GetCurrentThreadId();
        let joined = theirs != 0 && theirs != ours && AttachThreadInput(ours, theirs, 1) != 0;
        ShowWindow(window, SW_SHOW);
        BringWindowToTop(window);
        SetForegroundWindow(window);
        SetFocus(window);
        if joined {
            AttachThreadInput(ours, theirs, 0);
        }
        // The game holds the cursor in its window for mouse look: let it go.
        ClipCursor(std::ptr::null());
    }
}

fn density_row(ui: &mut egui::Ui, id: &str, title: &str, note: &str, value: &mut String) -> bool {
    let mut changed = false;
    let label = |v: &str| -> &'static str {
        match v {
            "high" => "Yüksek (%75)",
            "med" => "Orta (%50)",
            "low" => "Düşük (%25)",
            "min" => "Çok düşük (%10)",
            "none" => "Kapalı (%0)",
            _ => "Oyunun kendi (%100)",
        }
    };
    row(ui, title, note, |ui| {
        egui::ComboBox::from_id_salt(id)
            .selected_text(label(value.as_str()))
            .show_ui(ui, |ui| {
                for (v, l) in [
                    ("", "Oyunun kendi (%100)"),
                    ("high", "Yüksek (%75)"),
                    ("med", "Orta (%50)"),
                    ("low", "Düşük (%25)"),
                    ("min", "Çok düşük (%10)"),
                    ("none", "Kapalı (%0)"),
                ] {
                    changed |= ui.selectable_value(value, v.to_string(), l).changed();
                }
            });
    });
    changed
}

/// A ready profile's card: its title and what it is, click to apply.
fn profile_card(ui: &mut egui::Ui, title: &str, blurb: &str, selected: bool) -> egui::Response {
    egui::Frame::new()
        .fill(if selected { ACCENT_DIM } else { CARD })
        .stroke(Stroke::new(if selected { 2.0 } else { 1.0 }, if selected { ACCENT } else { BORDER }))
        .corner_radius(CornerRadius::same(12))
        .inner_margin(Margin::same(14))
        .show(ui, |ui| {
            ui.set_min_height(118.0);
            ui.set_width(ui.available_width());
            // (Top-down, not justified: a justified column stretched the words apart.)
            ui.with_layout(Layout::top_down(Align::Min), |ui| {
                ui.add(egui::Label::new(RichText::new(title).font(head(17.0)).color(if selected { ACCENT } else { TEXT })).wrap());
                ui.add_space(2.0);
                ui.add(egui::Label::new(RichText::new(blurb).size(12.5).color(MUTED)).wrap());
            });
        })
        .response
        .interact(egui::Sense::click())
        .on_hover_cursor(egui::CursorIcon::PointingHand)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gpu_names_are_shortened() {
        assert_eq!(short_gpu("NVIDIA GeForce RTX 3060"), "RTX 3060");
        assert_eq!(short_gpu("AMD Radeon RX 6600"), "RX 6600");
        assert_eq!(short_gpu(""), "—");
    }
}
