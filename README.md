<p align="center">
  <img src="docs/vi-riptide/banner.png" alt="VI Riptide" width="100%">
</p>

<p align="center"><b>English</b> · <a href="README.tr.md">Türkçe</a></p>

<h1 align="center">VI Riptide · v4</h1>

<p align="center"><b>Smooth play of the Xbox Series build on modest and mid-range PCs.</b><br>
A tuned compatibility layer and a custom Rust launcher, built and measured on an RTX 3060 · Ryzen 5 3500X · 16 GB RAM.<br>
<i>Built on VIctory / foxhound.</i></p>

<p align="center"><img src="docs/vi-riptide/home.png" alt="Launcher home page" width="780"></p>

> **Legal notice:** this repository holds no game files, game code, keys or extracted assets.
> Use it only with your own legal dump of the title. NVIDIA Streamline SDK DLLs are not redistributed here.
> All original code is licensed under **GPL-3.0-or-later** ([LICENSE](LICENSE)).

## Contents

- [What it is](#what-it-is)
- [The launcher](#the-launcher)
- [The compatibility layer](#the-compatibility-layer)
- [Getting started](#getting-started)
- [Built-in presets](#built-in-presets)
- [Optional third-party mods and SDKs](#optional-third-party-mods-and-sdks)
- [Repository layout](#repository-layout)
- [Building from source](#building-from-source)
- [Credits](#credits)

## What it is

VI Riptide has two parts:

| Part | File | What it does |
|---|---|---|
| **Compatibility layer** | `victory.exe` | Runs the title's x86-64 code, stands in for the console's services, and translates its GPU commands and shaders to Direct3D 12. |
| **Launcher** | `VIRiptide.exe` | Picks the game folder and a preset, turns every setting into the layer's `VICTORY_*` switches, prepares shaders and starts the game. |

On a PC the CPU and the GPU have separate memory, while the console shares one pool. Most of the work per frame is keeping the two in step, so the main bottleneck is the CPU, not the graphics card. The changes here cut that work.

## The launcher

`launcher-3060/` · Rust, `eframe` / `egui`.

- **Layout:** a dark sidebar with the logo and your profiles (or the settings' sections), and the page links at the top right: **Home · Settings · Log**.
- **Home:** full-page dusk art, a gradient **Play** button with a menu for shaders, pipelines, the cache folder and the log, and a summary of the console, upscaler, frame generation and GPU.
- **GTA VI colours:** a deep violet ground and the sunset of the VI logo (gold, orange, pink, violet).
- **Simple and Advanced modes:** Simple shows only Home, Graphics and Controls. Advanced shows every page and switch.
- **11 languages:** follows the Windows display language, or pick one by hand: Türkçe, English, Español, Português, Deutsch, Français, Italiano, Polski, Русский, 简体中文, 日本語.
- **In game:** `F1` opens the launcher's menu over the game (camera, mouse, priority, restart with new settings). `F3` switches the keyboard to driving controls. `F4` shows the performance panel.
- **Safe settings files:** settings and profiles are written to a temporary file first and then moved over, so an interrupted write never leaves a broken file.

<p align="center"><img src="docs/vi-riptide/graphics.png" alt="Graphics settings: FSR / DLSS and frame generation" width="780"></p>
<p align="center"><img src="docs/vi-riptide/game-menu.png" alt="The F1 menu over the game" width="640"></p>

## The compatibility layer

`apps/`, `crates/` · foxhound with our fixes and ported patches.

- **Stability:** fixed a `clamp(min > max)` panic in texture budgeting, and dropped texture catch-up spikes that ran 16 GB machines out of memory.
- **16 Leila patches (GPL-3.0):** paired `wave64` emulation, an open-water fix with a VRAM budget gate, giving memory back to Windows when RAM runs low, a primed pipeline library, neutral grey for textures still loading, faster write-watch and refresh checks, and floor, mirror and NaN picture fixes.
- **Less copy-back (`VICTORY_UNIFIED_BACK`):** GPU writes the CPU never reads are no longer copied back to RAM (measured **21.2 MB → 0.6 MB per frame**).
- **`watch.rs` fast path:** a single-pass query, an atomic fast path and a binary search instead of a linear scan.
- **Engine LOD and quality patches (from VIctory-Hydra, GPL-3.0):** byte-checked patches for LOD scale, small-object culling, vehicle LOD, shadows, foliage and the streaming pool.
- **Upscaling and frame generation:** the title's own FSR 4 path, AMD FidelityFX Frame Generation and NVIDIA DLSS / DLSS Frame Generation.

Detailed notes and measurements (Turkish): [GELISME-BELGESI.md](GELISME-BELGESI.md) · Architecture (Turkish): [SISTEM.md](SISTEM.md) · Changelog: [CHANGELOG.md](CHANGELOG.md) ([Türkçe](GUNCELLEMELER.md)).

## Getting started

1. Download the latest zip from **Releases** and extract it to a folder.
2. Keep `VIRiptide.exe` and `victory.exe` in the same folder.
3. Open `VIRiptide.exe` and choose your game dump folder on **Home**.
4. Pick a preset in the sidebar and press **Play**. The first start translates the shaders once.

**Requirements:** Windows 10/11 x64, a CPU with AVX2, a Direct3D 12 GPU (Shader Model 6.6 and mesh shaders).

## Built-in presets

| Preset | For |
|---|---|
| **This PC** | RTX 3060 12 GB / Ryzen 5 3500X / 16 GB: small texture packets, limited worker pools, safe NVIDIA defaults. |
| **RTX 4060 / i5-13400F** | Series S at 1080p FSR 4, work on the fast cores, Port 1 off for 8 GB cards. |
| **4 GB GPU** | Series S at 1280×720, small card buffers, texture levels on demand. |
| **Stock (pareto)** | The original `Play-VIctory.cmd` values, unchanged. |
| **Custom** | Chosen automatically when you change a setting. Save it under a name on the **Profiles** page. |

## Optional third-party mods and SDKs

These belong to their authors and are not part of VI Riptide. Put the DLLs **next to `VIRiptide.exe` and `victory.exe`**. The launcher has the game load them and never loads them itself.

| Component | Purpose | Source | Placement |
|---|---|---|---|
| **AMD FidelityFX SDK** | FSR Frame Generation (any GPU) | [FidelityFX-SDK](https://github.com/GPUOpen-LibrariesAndSDKs/FidelityFX-SDK/releases) | `amd_fidelityfx_loader_dx12.dll` and `amd_fidelityfx_framegeneration_dx12.dll` from `Kits/FidelityFX/signedbin/` into `fsr\` |
| **NVIDIA Streamline** | DLSS and DLSS Frame Generation | [Streamline](https://github.com/NVIDIAGameWorks/Streamline/releases) | Settings → Graphics → DLSS → Streamline folder: its `bin\x64` |
| **MFG Unlocker** (MIT) | Multi frame generation on RTX 20/30 | [MFG-Unlocker](https://github.com/dashdogy/MFG-Unlocker) | Keep as `MFGUnlocker.dll` (never `winmm.dll`; not together with `winhttp.dll`) |
| **Intel XeSS SDK** | XeSS frame generation for MFG Unlocker | [xess](https://github.com/intel/xess/releases) | `bin/libxess_fg.dll` and `bin/libxell.dll` into `RTXMFG-XeSS\` |
| **OptiScaler** (GPL-3.0) | Upscaler swap, FSR / XeSS frame generation | [OptiScaler](https://github.com/optiscaler/OptiScaler) | Rename to `winhttp.dll` (not `version.dll`, `dxgi.dll` or `winmm.dll`) |
| **DLSS Enabler** (MIT) | DLSS calls to FSR / XeSS | [DLSS-Enabler](https://github.com/artur-graniszewski/DLSS-Enabler) | Rename to `winhttp.dll` (not together with `MFGUnlocker.dll`) |
| **fakenvapi** (MIT) | Reflex / NVAPI shim (with OptiScaler) | [fakenvapi](https://github.com/optiscaler/fakenvapi) | `nvapi64.dll` next to `victory.exe` |

> These mods are not supported upstream. If the game crashes at start (for example `0xC0000409`), remove them first.

## Repository layout

| Path | Contents |
|---|---|
| `apps/`, `crates/` | The compatibility layer (`victory.exe`) |
| `crates/victory-gpu/src/streamline/fsr.rs` | AMD FidelityFX Frame Generation |
| `launcher-3060/` | The VI Riptide launcher |
| `launcher/` | foxhound's own C# launcher, kept for reference |
| `docs/` | Notes and screenshots (`docs/vi-riptide/`) |
| `CHANGELOG.md` · `GUNCELLEMELER.md` | Changelog in English and Turkish |
| `GELISME-BELGESI.md` · `SISTEM.md` | Development report and architecture (Turkish) |

## Building from source

Needs the Rust toolchain from `rust-toolchain.toml` and the MSVC C++ Build Tools.

```powershell
git clone -b v4 https://github.com/notrexa/Neon-Riptide-VI.git
cd Neon-Riptide-VI

# The compatibility layer (victory.exe)
cargo build --release --locked -p victory --target-dir target/dist

# The launcher
cd launcher-3060
cargo build --release
```

Copy `target\dist\release\victory.exe` and `launcher-3060\target\release\victory-launcher.exe` (renamed to `VIRiptide.exe`) into one folder.

## Credits

Built on the work of [Marvisak/VIctory](https://github.com/Marvisak/VIctory), [readmet3xt-lab/foxhound](https://github.com/readmet3xt-lab/foxhound), [DoubleGhosty/cool_fox](https://github.com/DoubleGhosty/cool_fox), the Leila patches, [ToLIManl/VIctory-Hydra](https://github.com/ToLIManl/VIctory-Hydra) and the AMD FidelityFX SDK. The launcher's layout takes after [VILauncher](https://github.com/dazacode/vilauncher).
