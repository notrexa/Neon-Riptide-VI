# Changelog

**English** · [Türkçe](GUNCELLEMELER.md)

## v4.7.1 · Smaller unused RT/BVH pool · 4 December 2026

### Layer (`victory.exe`)
- **Unused 250 MiB RT/BVH pool shrunk to 16 MiB** (`0x325E763`): applies only with `VICTORY_RT_POOL_LOW=1` and the BVH stub on (`VICTORY_BVH_STUB` not `0`, `VICTORY_BVH_BUILDER` not `1`); frees about 234 MiB. Stock bytes verified against `game_scarlett_master.exe` 1.0.2.1.

## v4.7.0 · Launcher fixes, 16 GB RAM saver & sharp Antigravity profile · 3 December 2026

### Layer (`victory.exe`)
- **`CPedPopulation` reset site length fixed** (21 bytes): the pedestrian density patch now applies (`Done`) instead of being refused.
- **`VICTORY_BVH_STUB` and `VICTORY_COPY_SCOPED` on by default** (`=0` turns each off); the CPU affinity policy is printed once at start.

### Launcher (`VIRiptide.exe`)
- **Small-object cull and world LOD settings now take effect:** they were sent at the title's own values (cull 1.0, LOD 0.50), so nothing changed. Cull presets are 2.0 / 3.0 / 4.5 (slider 1.5–12); LOD slider 0.05–0.45. Old saved values are migrated.
- **Traffic switch no longer overrides the vehicle LOD slider:** +3.5 bias only when the slider is left at 0.
- **No needless shader preparation** when only the frame-generation multiple, process priority or fast-core options change.
- **Shader preparation logs to `hazirlik-calistirma.log`**, so the previous game log is kept.
- **Simple mode LOD preset** lights up only when the values match it exactly.
- **DLSS frame generation** always gets the Streamline folder; English notes translated.
- **New: "16 GB RAM tasarrufu (LITE)"** (from VIctory-LITE): smaller shadow windows and an earlier texture pass (`VICTORY_WINDOW_KB=512`, `VICTORY_WINDOW_TAILS=1`, `VICTORY_EARLY_TEXTURES_MS=100`); no shader re-preparation.
- **Antigravity profile:** sharp visuals restored (DLSS Balanced, trees and 1024 px shadows on, no `MIP_BIAS`), 50% world LOD, 25% traffic/peds, `VICTORY_RT_POOL_LOW=1`.
- Sidebar shows the version and git build number.

## v4.6 · Foxhound 0.8.3.5 & Mandy CPU Ports · 3 December 2026

### Layer (`victory.exe`)
- **Skip unused RT BVH builder CPU work (`VICTORY_BVH_STUB=1`, from `foxhound v0.8.3.5` / PR #418):** interposes `XboxBvhBuilder.dll` and skips all 8 build/copy/rehydrate/validation calls when ray-tracing shaders are off — eliminating thousands of dropped BVH dispatches and CPU upload allocations per frame.
- **Scoped buffer-copy invalidation (`VICTORY_COPY_SCOPED=1`, from `foxhound` PR #552 / `mandy`):** a title buffer copy or placed copy invalidates only the pre-refreshed copies whose range (or aliased pages) it actually touches, instead of flushing and re-gathering every pre-refreshed copy in the submission.
- **Skip identical card write-back landings (`VICTORY_LAND_SAME`, default on; `=0` off, from `foxhound` PR #552 / `mandy`):** avoids rewriting title memory and marking 600-frame shader-write penalties when title memory already holds the bytes the card wrote.

### Launcher (`VIRiptide.exe`)
- **`Antigravity ayarları` profile updated:** now automatically enables `VICTORY_BVH_STUB=1` and `VICTORY_COPY_SCOPED=1` alongside 6-core CPU affinity balancing (`VICTORY_CPU_AFFINITY=balance`), 3 DirectStorage workers, `2048 MB` streaming pool, `50%` world LOD, and low traffic/ped density.

## v4.5 · Antigravity CPU/RAM & Density · 3 December 2026

### Layer
- **6-core CPU affinity balancing (`VICTORY_CPU_AFFINITY`):** intercepts `SetThreadGroupAffinity` and `SetThreadAffinityMask` (`api-ms-win-core-processtopology-*`). On `<= 8` logical processors (such as 6c/6t Ryzen 5 3500X), defaults to `balance`: unlocks Xbox 7-core / 14-thread (`0x3FFF`) hard-pins to all host cores while setting `SetThreadIdealProcessorEx` modulo the host core count for even load distribution and L2 locality. On `> 8` processors, defaults to `remap` (safely folds out-of-range bits). Override with `VICTORY_CPU_AFFINITY=stock|remap|balance`.
- **DirectStorage worker cap on `<= 8` threads:** defaults to `(logical / 2).max(2)` workers (e.g., 3 instead of 6 on 6c/6t) to reduce CPU contention and temporary decompression RAM (`VICTORY_DSTORAGE_WORKERS` still overrides).
- **Live traffic & pedestrian density patches (`VICTORY_VEHICLE_DENSITY`, `VICTORY_PED_DENSITY`):** byte-verified patches for `CVehiclePopulation` (`+0x0b94800`, `+0x095c709`) and `CPedPopulation` (`+0x06dd58a0`, `+0x3b68cd0`, `+0x00e9f40`) supporting `none`, `min`, `low`, `med`, `high`, or `0.0..1.0`.

### Launcher (`VIRiptide.exe`)
- **New built-in profile: `Antigravity ayarları`:** one-click 6-core CPU + 16 GB RAM preset (Series S, `2048 MB` streaming pool, `50%` world LOD distance, `low` traffic & ped density, `VICTORY_CPU_AFFINITY=balance`, `VICTORY_DSTORAGE_WORKERS=3`).
- **New UI controls (Simple & Advanced modes):** Vehicle density (`VICTORY_VEHICLE_DENSITY`), Pedestrian density (`VICTORY_PED_DENSITY`), Streaming memory pool (`VICTORY_STREAM_POOL_MB`), and World LOD distance (`VICTORY_WORLD_DIST_SCALE`) — all excluded from shader cache invalidation.

## v4.4 · Riptide · 2 December 2026

### Repository
- **The repository is now `notrexa/Riptide`.** The launcher's home page reads its updates from there; the READMEs' `git clone` line uses the new name.

### Layer
- **Compact performance monitor (F4):** large FPS, frame time, coloured CPU and GPU load bars, VRAM and RAM in the top-left corner. Turned on by the launcher's "FPS & performance HUD" switch, toggled in game with F4; works in normal (non-diagnostics) builds. The old detailed panel: `VICTORY_PANEL=full`.
- **Experimental FPS trims:** skip tree and shadow draws, `VICTORY_MIP_BIAS` (textures drop to lower mips sooner), `VICTORY_WORLD_DIST_SCALE` down to 0.10 (was 0.20). Not tried in game yet.

### Launcher
- **New look (VILauncher colours):** neutral black and grey, a solid pink PLAY button, 10 px rounded corners. Pages slide in when switched; sidebar rows, the top links, switches and PLAY light up smoothly under the pointer.
- **Profile search box** at the top of the sidebar.
- **Reopen the launcher after the game:** with "close the launcher when the game starts" on, the launcher comes back when the game ends and shows the exit code if it crashed.
- **New settings:** no shadows, no reflections, less distant traffic.
- Inactive top links are now grey (they were all white).

## v4.3 · VI Riptide · 2 December 2026

### New name: VI Riptide
- The project is now **VI Riptide**. The launcher window, the F1 in-game menu, the docs and the pictures carry the new name; the launcher exe is `VIRiptide.exe`.
- **New logo:** a gold → orange → pink → violet "VI" with a palm and a cyan wave, and a pink "Riptide". At the top of the sidebar and on the home page.
- **New home art:** a beach at dusk with palms and a lit shoreline. The F1 menu's top strip shows the same art and logo.
- Old banners and logos removed from the repo; pictures now live in `docs/vi-riptide/`.

### Repository
- **README in English and Turkish:** [README.md](README.md) · [README.tr.md](README.tr.md), with a language switch at the top.
- **Changelog in both languages:** this file in English, [GUNCELLEMELER.md](GUNCELLEMELER.md) in Turkish.

## v4.2 · 2 December 2026

### Launcher redesign in GTA VI colours
- **New layout (after VILauncher):** a dark sidebar with the logo, the profile list or the settings' sections, view mode and language; page links at the top right (**Home · Settings · Log**). The bottom bar is gone: Play is on the home page and in the top row of the other pages.
- **Home:** full-page art, a sunset-gradient Play button with a ⋮ menu (compile shaders, warm pipelines, cache folder, log), and a summary of console, upscaler, frame generation and GPU.
- **GTA VI palette:** a deep violet ground and the VI logo's gold, orange, pink and violet. The current page is underlined in the sunset; the current settings section has a pink bar.
- **Settings pages:** titled groups of rows, name and hint at the left, control at the right. New app icon.
- **Robustness:** settings and profiles are written to a temporary file and moved over, so an interrupted write never breaks them. The window title is a single constant (the F1 menu looks for it).
- Also brought in: close the launcher when the game starts, the FPS panel switch (`VICTORY_PANEL`, F4), skipping trees (`VICTORY_NO_TREES`).

## v4.1 · 2 December 2026

### Launcher: Simple Mode and 11 languages
- **Simple Mode (default):** three pages (Home, Graphics, Controls), one-click profile choice on Home, a three-step view distance / quality preset. Advanced Mode shows everything.
- **11 languages with automatic detection** of the Windows display language; Chinese and Japanese load Windows' CJK fonts.
- The sidebar, pages, F1 menu and hints are translated.

## v4.0 · 2 December 2026

### Compatibility layer (foxhound + Leila + Hydra patches)
- **Stability:** fixed the `quiet_budget` `clamp(min > max)` panic; texture catch-up removed from the perf pack (it ran 16 GB machines out of memory).
- **16 Leila patches (GPL-3.0):** paired `wave64` emulation, open-water fix with a VRAM budget gate, giving memory back to Windows on tight RAM, a primed pipeline library, neutral grey for textures still loading, faster write-watch and refresh checks, floor / mirror / NaN picture fixes.
- **`VICTORY_UNIFIED_BACK`:** GPU writes the CPU never reads are not copied back (21.2 MB → 0.6 MB per frame).
- **`watch.rs` fast path:** single-pass query, atomic fast path, binary search.
- **Hydra engine patches (GPL-3.0):** byte-checked LOD, culling, vehicle LOD, shadow, foliage and stream-pool overrides.
- **F3 driving mode:** `W` throttle, `S` brake / reverse, `Space` handbrake.

### Launcher and presets
- Legacy VIctory-NVIDIA layer options removed (old settings move to the foxhound layer).
- Hydra LOD / shadow / fog controls on the Graphics page; a warning when `MFGUnlocker.dll` and `winhttp.dll` are both present.
- GTA PC key layout, borderless + 2X frame generation + small texture packets preset.

## v3.0 · 30 November 2026

First built release (launcher and `victory.exe` on the Releases page).
- **F1 menu:** grows with the screen (up to 1180×900) and scrolls when it does not fit; option labels no longer wrap.
- **OptiScaler / DLSS Enabler only in the game:** kept as `winhttp.dll`, which the game loads and the launcher never does (as `version.dll` it closed the launcher when the F1 menu opened).

## v2.4 · 30 November 2026
- New logo and icon; the banner over the launcher.
- **Updates on the home page:** the newest changelog section and the latest commits, fetched from GitHub with Windows' own curl (no account, no personal data).

## v2.3 · 30 November 2026
- New name for the project (formerly VIctory Launcher 3060).
- **Mods only in the game (`VICTORY_PRELOAD_DLLS`):** mods are no longer loaded into the launcher.
- **Coalesced uploads (`VICTORY_UM_COALESCE_KB`)** and a pageable **CPU heap** for card copies (`VICTORY_CARD_CPU_HEAP`).
- **Profiles page:** ready presets and your own saved ones (`profiller.json`).
- Shaders are translated once before play when the layer or a shader-related setting changed.

## v2.2 · 29 November 2026
- **Series S FSR is Quality only** (other modes ended the game).
- The F1 menu also opens when the launcher is minimized.
- Shader fixes from VIctory-NVIDIA (`s_min` / `s_max`, constant tables, faces drawing fully).
- GPU step limit 12288 → 65536 (removes 18–24 ms hitches in busy streets).
- New "4 GB GPU" preset; reflection estimate and water light switches (both off by default).
- [SISTEM.md](SISTEM.md): how the system works (Turkish).

## v2.1 · 28 November 2026
- **Upscaler choice** (the title's own, FSR, DLSS), **mode** (Native to Ultra Performance) and **frame generation** (off, FSR, DLSS).
- foxhound's settings in the launcher: window mode, frame rate, Series X native 1440p, VRAM limit, process priority, diagnostics build.

## v2 · 28 November 2026
- **New base:** foxhound 0.2.0-pre.4 instead of cool_fox (soft views, cheaper descriptor sync, live controls file, shader and pipeline tools). Our v1 fixes carried over (game watchdog off, waiting out out-of-memory, small adaptive texture packets, fast loading in menus).
- **FSR Frame Generation (experimental)** with the AMD FidelityFX SDK.
- New launcher design and the **F1 in-game menu**.
