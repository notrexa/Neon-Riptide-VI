<p align="center">
  <img src="docs/vl3060/neon-riptide-vi-banner.png" alt="Neon Riptide VI" width="100%">
</p>

<p align="center">
  <img src="docs/vl3060/neon-riptide-vi-logo.png" alt="Neon Riptide VI logo" width="180">
</p>

<h1 align="center">Neon Riptide VI · v4</h1>

<p align="center"><b>Smooth gameplay on modest and mid-range PCs.</b><br>
Tuned presets, compatibility layer patches, and a custom Rust launcher built around RTX 3060 · Ryzen 5 3500X · 16 GB RAM.<br>
<i>Built on VIctory / foxhound (formerly VIctory Launcher 3060).</i></p>

<p align="center"><img src="docs/vl3060/launcher-ana-sayfa.png" alt="Launcher home view" width="760"></p>

> **Legal Notice:** This repository contains no game files, game code, cryptographic keys, or extracted assets.
> Use only with a legal copy of your own title dump. Third-party NVIDIA Streamline SDK DLLs are not redistributed here.
> All original code in this project is licensed under **GPL-3.0-or-later** ([LICENSE](LICENSE)).

## What's New in v4

Detailed technical notes and measurements: [GELISME-BELGESI.md](GELISME-BELGESI.md) · Full changelog: [GUNCELLEMELER.md](GUNCELLEMELER.md) · Architecture: [SISTEM.md](SISTEM.md).

### Launcher (`launcher-3060` → `NeonRiptideVI.exe`)
- **Simple Mode (default) & Advanced Mode:** Simple Mode streamlines the sidebar to **Home**, **Graphics**, and **Controls**, hiding low-level `VICTORY_*` environment clutter while keeping 1-click profile switching on Home and a 3-button **View Distance / Quality preset** (*Stock / Balanced / High FPS*) in Graphics. Switch back to **Advanced** at any time for all 7 tabs and full tuning.
- **11-Language UI with Automatic OS Detection:** Automatically detects your Windows display language via `GetUserDefaultUILanguage()` (`Auto`), with manual override for **Türkçe, English, Español, Português, Deutsch, Français, Italiano, Polski, Русский, 简体中文, 日本語** (loading Windows CJK fallback fonts automatically when Chinese or Japanese is selected).
- **F1 In-Game Overlay & F3 Driving Mode:** Press `F1` inside the game window for live camera/mouse/sensitivity/priority adjustments and 1-click restart; press `F3` in vehicles to toggle Driving WASD (`W` = throttle, `S` = brake/reverse, `Space` = handbrake).
- **Mod Safety & RAGE 9 Engine Controls:** Exposed byte-checked Hydra LOD/shadow/cull knobs in Graphics and added startup warnings for conflicting `MFGUnlocker.dll` + `winhttp.dll` combinations.

### Compatibility Layer (`foxhound` + Leila + Hydra patches)
- **Stability & `quiet_budget` Crash Fix:** Resolved the `clamp(min > max)` panic in `draw.rs` and removed aggressive `VICTORY_TEXTURE_CATCHUP=1` spikes on 16 GB systems.
- **16 Leila Patches (GPL-3.0):** Paired `wave64` emulation (`0008`), open-water 16×16 fix + VRAM budget gate (`0004`, keyed by `VICTORY_WATER_TILE_SLOTS`), gentle working-set trim on tight RAM (`0012`), primed static-sampler pipeline library (`0006`), neutral grey waiting texture slots (`0022`), batched/AVX2/word-at-a-time write-watch & refresh optimizations (`0007`, `0010`, `0026–0030`), and floor/mirror/NaN visual fixes (`0021`, `0023–0025`).
- **`VICTORY_UNIFIED_BACK` Copy-Back Reduction:** Classifies GPU-written memory regions so buffers unread by the CPU avoid system-RAM readback (measured **21.2 MB → 0.6 MB/frame**).
- **`watch.rs` Lock Fast-Path:** Single-pass `ask_once`, atomic `KEPT` fast-path, and $O(\log N)$ `ahead_contains` range search.
- **Hydra RAGE 9 LOD / Quality Overrides (`ToLIManl/VIctory-Hydra`, GPL-3.0):** Byte-checked runtime patches in `victory-loader` (`VICTORY_LOD_SCALE`, `VICTORY_SMALL_CULL`, `VICTORY_VEHICLE_LOD_BIAS`, `VICTORY_LOW_SHADOWS`, shadow/foliage/stream-pool options).
- **Upscaling & Frame Generation:** Built-in FSR 4 path (`VICTORY_FSR_PATH`), AMD FidelityFX Frame Generation (`VICTORY_FRAMEGEN=fsr`), and NVIDIA DLSS / Frame Generation support (`Series S` & `Series X` profiles).

<p align="center"><img src="docs/vl3060/launcher-grafik.png" alt="Graphics tab: FSR / DLSS and Frame Generation" width="760"></p>
<p align="center"><img src="docs/vl3060/oyun-ici-menu.png" alt="In-game F1 overlay menu" width="620"></p>

## Optional Third-Party Mods & SDKs

Third-party binaries belong to their respective authors and are not part of Neon Riptide VI. Place optional DLLs **next to `NeonRiptideVI.exe` and `victory.exe`** — the launcher injects detected game-side DLLs without loading them into the launcher UI process itself.

| Component | Purpose | Source | Placement / Filename |
|---|---|---|---|
| **AMD FidelityFX SDK** | FSR Frame Generation (all GPUs) | [GPUOpen-LibrariesAndSDKs/FidelityFX-SDK](https://github.com/GPUOpen-LibrariesAndSDKs/FidelityFX-SDK/releases) | Copy `amd_fidelityfx_loader_dx12.dll` & `amd_fidelityfx_framegeneration_dx12.dll` from `Kits/FidelityFX/signedbin/` into `fsr\` |
| **NVIDIA Streamline** | DLSS & DLSS Frame Generation | [NVIDIAGameWorks/Streamline](https://github.com/NVIDIAGameWorks/Streamline/releases) | Point Launcher → **Graphics** → **DLSS** → **Streamline folder** to `bin\x64` |
| **MFG Unlocker** (MIT) | Multi-Frame Gen on RTX 20/30 | [dashdogy/MFG-Unlocker](https://github.com/dashdogy/MFG-Unlocker) | Keep as `MFGUnlocker.dll` (**never** `winmm.dll`; do not combine with `winhttp.dll`) |
| **Intel XeSS SDK** | XeSS Frame Gen path for MFG Unlocker | [intel/xess](https://github.com/intel/xess/releases) | Copy `bin/libxess_fg.dll` & `bin/libxell.dll` into `RTXMFG-XeSS\` |
| **OptiScaler** (GPL-3.0) | Upscaler swap / FSR/XeSS Frame Gen | [optiscaler/OptiScaler](https://github.com/optiscaler/OptiScaler) | Rename to `winhttp.dll` (do **not** use `version.dll`, `dxgi.dll`, or `winmm.dll`) |
| **DLSS Enabler** (MIT) | Translates DLSS calls to FSR/XeSS | [artur-graniszewski/DLSS-Enabler](https://github.com/artur-graniszewski/DLSS-Enabler) | Rename installer DLL to `winhttp.dll` (do not run alongside `MFGUnlocker.dll`) |
| **fakenvapi** (MIT) | Reflex / NVAPI shim (with OptiScaler) | [optiscaler/fakenvapi](https://github.com/optiscaler/fakenvapi) | Place `nvapi64.dll` next to `victory.exe` |

> Third-party mods are unsupported upstream; remove them first if you encounter startup crashes (such as `0xC0000409`).

## Repository Structure

| Path | Contents |
|---|---|
| `apps/`, `crates/` | Compatibility layer (`victory.exe`): `foxhound` + Leila + Hydra + `UNIFIED_BACK` + FSR Frame Gen |
| `crates/victory-gpu/src/streamline/fsr.rs` | AMD FidelityFX Frame Generation integration |
| `launcher-3060/` | Custom Neon Riptide VI launcher (Rust, `eframe`/`egui`, 11 languages, Simple/Advanced modes) |
| `launcher/` | Upstream `foxhound` C# launcher (kept for reference) |
| `docs/` | Architecture notes and UI screenshots |
| `GELISME-BELGESI.md` · `GUNCELLEMELER.md` | Development progression report and detailed changelog |

## Building from Source

**Requirements:** Windows 10/11 x64, CPU with AVX2, DirectX 12 GPU (Shader Model 6.6 & mesh shaders), Rust toolchain (`rust-toolchain.toml`), and MSVC C++ Build Tools.

```powershell
git clone -b v4 https://github.com/notrexa/Neon-Riptide-VI.git
cd Neon-Riptide-VI

# Build compatibility layer (victory.exe)
cargo build --release --locked -p victory --target-dir target/dist

# Build Neon Riptide VI launcher
cd launcher-3060
cargo build --release
```

Copy `target\dist\release\victory.exe` and `launcher-3060\target\release\victory-launcher.exe` (optionally renamed to `NeonRiptideVI.exe`) into the same folder, then launch `NeonRiptideVI.exe` and select your game dump folder on the **Home** tab.

## Built-in Presets

| Profile | Target Hardware & Behavior |
|---|---|
| **For this PC** | Tuned for RTX 3060 12 GB / Ryzen 5 3500X / 16 GB RAM: balanced CPU worker limits, small texture staging packets, safe NVIDIA defaults |
| **RTX 4060 / i5-13400F** | Series S 1080p FSR4, fast-core scheduling, Port 1 off for 8 GB cards |
| **4 GB GPU** | Series S 1280×720, reduced GPU buffer sizes, on-demand mip levels |
| **Stock (pareto)** | Unmodified baseline `Play-VIctory.cmd` settings |
| **Custom** | Automatically selected whenever you customize an engine or graphics switch |

## Credits

Built upon the work of [Marvisak/VIctory](https://github.com/Marvisak/VIctory), [readmet3xt-lab/foxhound](https://github.com/readmet3xt-lab/foxhound), [DoubleGhosty/cool_fox](https://github.com/DoubleGhosty/cool_fox), Leila patches, [ToLIManl/VIctory-Hydra](https://github.com/ToLIManl/VIctory-Hydra), and the AMD FidelityFX SDK.
