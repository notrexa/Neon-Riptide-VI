<p align="center">
  <img src="docs/vi-riptide/banner.png" alt="VI Riptide" width="100%">
</p>

<p align="center"><a href="README.md">English</a> · <b>Türkçe</b></p>

<h1 align="center">VI Riptide · v4</h1>

<p align="center"><b>Xbox Series sürümünü düşük ve orta seviye PC'lerde akıcı oynatmak için.</b><br>
Ayarlanmış bir uyumluluk katmanı ve kendi yazdığımız Rust launcher'ı; RTX 3060 · Ryzen 5 3500X · 16 GB RAM üzerinde derlenip ölçüldü.<br>
<i>VIctory / foxhound tabanlı.</i></p>

<p align="center"><img src="docs/vi-riptide/home.png" alt="Launcher ana sayfası" width="780"></p>

> **Yasal not:** bu depoda oyun dosyası, oyun kodu, anahtar ya da oyundan çıkarılmış içerik yoktur.
> Yalnızca kendi yasal oyun dökümünle kullan. NVIDIA Streamline SDK DLL'leri burada dağıtılmaz.
> Tüm özgün kod **GPL-3.0-or-later** lisanslıdır ([LICENSE](LICENSE)).

## İçindekiler

- [Bu nedir](#bu-nedir)
- [Launcher](#launcher)
- [Uyumluluk katmanı](#uyumluluk-katmanı)
- [Başlarken](#başlarken)
- [Hazır profiller](#hazır-profiller)
- [İsteğe bağlı modlar ve SDK'lar](#isteğe-bağlı-modlar-ve-sdklar)
- [Depo düzeni](#depo-düzeni)
- [Kaynaktan derleme](#kaynaktan-derleme)
- [Teşekkürler](#teşekkürler)

## Bu nedir

VI Riptide iki parçadan oluşur:

| Parça | Dosya | Ne yapar |
|---|---|---|
| **Uyumluluk katmanı** | `victory.exe` | Oyunun x86-64 kodunu çalıştırır, konsolun servislerini taklit eder, ekran kartı komutlarını ve gölgelendiricileri Direct3D 12'ye çevirir. |
| **Launcher** | `VIRiptide.exe` | Oyun klasörünü ve profili seçtirir, her ayarı katmanın `VICTORY_*` anahtarlarına çevirir, gölgelendiricileri hazırlar ve oyunu başlatır. |

PC'de işlemci ve ekran kartının belleği ayrıdır; konsolda ise tek bir ortak bellek vardır. Her karedeki işin büyük kısmı bu ikisini eşit tutmaktır. Bu yüzden asıl darboğaz ekran kartı değil, işlemcidir. Buradaki değişiklikler bu işi azaltır.

## Launcher

`launcher-3060/` · Rust, `eframe` / `egui`.

- **Düzen:** solda logo ve profillerin (ya da ayar bölümlerinin) olduğu koyu bir yan menü, sağ üstte sayfa bağlantıları: **Ana sayfa · Ayarlar · Günlük**.
- **Ana sayfa:** tam ekran gün batımı görseli, gün batımı geçişli **OYNA** düğmesi ve yanında gölgelendirici, pipeline, önbellek klasörü ve günlük menüsü. Altında konsol, büyütücü, kare üretimi ve ekran kartı özeti.
- **GTA VI renkleri:** derin mor zemin ve VI logosunun gün batımı renkleri (altın, turuncu, pembe, mor).
- **Basit ve Gelişmiş mod:** Basit modda yalnızca Ana sayfa, Grafik ve Kontroller görünür. Gelişmiş modda tüm sayfalar ve anahtarlar.
- **11 dil:** Windows'un görüntü dilini izler ya da elle seçilir: Türkçe, English, Español, Português, Deutsch, Français, Italiano, Polski, Русский, 简体中文, 日本語.
- **Oyun içinde:** `F1` launcher'ın menüsünü oyunun üstünde açar (kamera, fare, öncelik, yeni ayarlarla yeniden başlatma). `F3` klavyeyi araba kontrollerine geçirir. `F4` performans panelini gösterir.
- **Güvenli ayar dosyaları:** ayarlar ve profiller önce geçici bir dosyaya yazılıp sonra yerine taşınır; yarıda kalan bir yazma dosyayı bozmaz.

<p align="center"><img src="docs/vi-riptide/graphics.png" alt="Grafik ayarları: FSR / DLSS ve kare üretimi" width="780"></p>
<p align="center"><img src="docs/vi-riptide/game-menu.png" alt="Oyunun üstünde F1 menüsü" width="640"></p>

## Uyumluluk katmanı

`apps/`, `crates/` · foxhound, bizim düzeltmelerimiz ve taşınan yamalarla.

- **Kararlılık:** doku bütçesindeki `clamp(min > max)` paniği düzeltildi; 16 GB'lık makinelerde belleği bitiren ani doku yüklemeleri kaldırıldı.
- **16 Leila yaması (GPL-3.0):** eşli `wave64` öykünmesi, VRAM bütçe kapılı açık su düzeltmesi, RAM azalınca belleği Windows'a geri verme, önceden hazırlanmış pipeline kütüphanesi, yüklenmekte olan dokular için nötr gri, daha hızlı yazma izleme ve tazeleme kontrolleri, zemin, ayna ve NaN görüntü düzeltmeleri.
- **Daha az geri kopyalama (`VICTORY_UNIFIED_BACK`):** işlemcinin hiç okumadığı ekran kartı yazıları artık RAM'e geri kopyalanmıyor (ölçülen: **karede 21,2 MB → 0,6 MB**).
- **`watch.rs` hızlı yolu:** tek geçişli sorgu, atomik hızlı yol ve doğrusal tarama yerine ikili arama.
- **Motor LOD ve kalite yamaları (VIctory-Hydra'dan, GPL-3.0):** LOD ölçeği, küçük nesne ayıklama, araç LOD'u, gölgeler, bitki örtüsü ve akış havuzu için bayt kontrollü yamalar.
- **Büyütme ve kare üretimi:** oyunun kendi FSR 4 yolu, AMD FidelityFX Frame Generation ve NVIDIA DLSS / DLSS Frame Generation.

Ayrıntılı notlar ve ölçümler: [GELISME-BELGESI.md](GELISME-BELGESI.md) · Mimari: [SISTEM.md](SISTEM.md) · Güncellemeler: [GUNCELLEMELER.md](GUNCELLEMELER.md) ([English](CHANGELOG.md)).

## Başlarken

1. **Releases** sayfasından son zip'i indir ve bir klasöre çıkar.
2. `VIRiptide.exe` ile `victory.exe` aynı klasörde dursun.
3. `VIRiptide.exe`'yi aç ve **Ana sayfa**'dan oyun dökümünün klasörünü seç.
4. Yan menüden bir profil seç ve **OYNA**'ya bas. İlk açılışta gölgelendiriciler bir kez çevrilir.

**Gerekenler:** Windows 10/11 x64, AVX2'li işlemci, Direct3D 12 ekran kartı (Shader Model 6.6 ve mesh shader).

## Hazır profiller

| Profil | Kimin için |
|---|---|
| **Bu PC için** | RTX 3060 12 GB / Ryzen 5 3500X / 16 GB: küçük doku paketleri, sınırlı iş parçacığı havuzları, NVIDIA için güvenli varsayılanlar. |
| **RTX 4060 / i5-13400F** | Series S, 1080p FSR 4, işler hızlı çekirdeklerde, 8 GB kartlar için Port 1 kapalı. |
| **4 GB ekran kartı** | Series S, 1280×720, küçük kart tamponları, dokular gerektikçe. |
| **Orijinal (pareto)** | `Play-VIctory.cmd`'nin değerleri, değiştirilmeden. |
| **Özel** | Bir ayarı değiştirince kendiliğinden seçilir. **Profiller** sayfasından bir adla kaydedebilirsin. |

## İsteğe bağlı modlar ve SDK'lar

Bunlar kendi yazarlarına aittir, VI Riptide'ın parçası değildir. DLL'leri **`VIRiptide.exe` ve `victory.exe`'nin yanına** koy. Launcher bunları oyuna yükletir, kendisi asla yüklemez.

| Bileşen | Ne işe yarar | Kaynak | Nereye |
|---|---|---|---|
| **AMD FidelityFX SDK** | FSR kare üretimi (her ekran kartı) | [FidelityFX-SDK](https://github.com/GPUOpen-LibrariesAndSDKs/FidelityFX-SDK/releases) | `Kits/FidelityFX/signedbin/` içinden `amd_fidelityfx_loader_dx12.dll` ve `amd_fidelityfx_framegeneration_dx12.dll` → `fsr\` |
| **NVIDIA Streamline** | DLSS ve DLSS kare üretimi | [Streamline](https://github.com/NVIDIAGameWorks/Streamline/releases) | Ayarlar → Grafik → DLSS → Streamline klasörü: `bin\x64` |
| **MFG Unlocker** (MIT) | RTX 20/30'da çoklu kare üretimi | [MFG-Unlocker](https://github.com/dashdogy/MFG-Unlocker) | `MFGUnlocker.dll` adıyla kalsın (asla `winmm.dll` değil; `winhttp.dll` ile birlikte değil) |
| **Intel XeSS SDK** | MFG Unlocker için XeSS kare üretimi | [xess](https://github.com/intel/xess/releases) | `bin/libxess_fg.dll` ve `bin/libxell.dll` → `RTXMFG-XeSS\` |
| **OptiScaler** (GPL-3.0) | Büyütücü değiştirme, FSR / XeSS kare üretimi | [OptiScaler](https://github.com/optiscaler/OptiScaler) | Adını `winhttp.dll` yap (`version.dll`, `dxgi.dll` ya da `winmm.dll` değil) |
| **DLSS Enabler** (MIT) | DLSS çağrılarını FSR / XeSS'e çevirir | [DLSS-Enabler](https://github.com/artur-graniszewski/DLSS-Enabler) | Adını `winhttp.dll` yap (`MFGUnlocker.dll` ile birlikte değil) |
| **fakenvapi** (MIT) | Reflex / NVAPI katmanı (OptiScaler ile) | [fakenvapi](https://github.com/optiscaler/fakenvapi) | `nvapi64.dll` → `victory.exe`'nin yanına |

> Bu modlar üst projede desteklenmiyor. Oyun açılışta çökerse (ör. `0xC0000409`) önce bunları kaldır.

## Depo düzeni

| Yol | İçerik |
|---|---|
| `apps/`, `crates/` | Uyumluluk katmanı (`victory.exe`) |
| `crates/victory-gpu/src/streamline/fsr.rs` | AMD FidelityFX kare üretimi |
| `launcher-3060/` | VI Riptide launcher'ı |
| `launcher/` | foxhound'un kendi C# launcher'ı, karşılaştırma için |
| `docs/` | Notlar ve ekran görüntüleri (`docs/vi-riptide/`) |
| `CHANGELOG.md` · `GUNCELLEMELER.md` | İngilizce ve Türkçe güncelleme notları |
| `GELISME-BELGESI.md` · `SISTEM.md` | Gelişme raporu ve mimari |

## Kaynaktan derleme

`rust-toolchain.toml`'daki Rust sürümü ve MSVC C++ Build Tools gerekir.

```powershell
git clone -b v4 https://github.com/notrexa/Neon-Riptide-VI.git
cd Neon-Riptide-VI

# Uyumluluk katmanı (victory.exe)
cargo build --release --locked -p victory --target-dir target/dist

# Launcher
cd launcher-3060
cargo build --release
```

`target\dist\release\victory.exe` ile `launcher-3060\target\release\victory-launcher.exe`'yi (adını `VIRiptide.exe` yaparak) aynı klasöre kopyala.

## Teşekkürler

[Marvisak/VIctory](https://github.com/Marvisak/VIctory), [readmet3xt-lab/foxhound](https://github.com/readmet3xt-lab/foxhound), [DoubleGhosty/cool_fox](https://github.com/DoubleGhosty/cool_fox), Leila yamaları, [ToLIManl/VIctory-Hydra](https://github.com/ToLIManl/VIctory-Hydra) ve AMD FidelityFX SDK üzerine kurulu. Launcher'ın düzeni [VILauncher](https://github.com/dazacode/vilauncher)'dan esinlendi.
