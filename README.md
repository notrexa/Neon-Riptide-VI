<p align="center">
  <img src="docs/vl3060/neon-riptide-vi-banner.png" alt="Neon Riptide VI" width="100%">
</p>

<p align="center">
  <img src="docs/vl3060/neon-riptide-vi-logo.png" alt="Neon Riptide VI logo" width="180">
</p>

<h1 align="center">Neon Riptide VI · v3.0</h1>

<p align="center"><b>Düşük sistemde akıcı oynatmak.</b><br>
RTX 3060 · Ryzen 5 3500X · 16 GB RAM için ayarlar, düzeltmeler ve kendi launcher'ımız.<br>
<i>VIctory tabanlı (eski adı: VIctory Launcher 3060).</i></p>

<p align="center"><img src="docs/vl3060/launcher-ana-sayfa.png" alt="Launcher ana sayfa" width="760"></p>

> **Yasal not:** Bu depoda hiçbir oyun dosyası, oyun kodu, anahtar ya da oyundan çıkarılmış veri yoktur. Yalnızca
> çalıştırmaya yasal hakkın olan kendi kopyanla kullan. AMD FidelityFX DLL'leri de depoda değildir (aşağıya bak).
> Tüm özgün kod **GPL-3.0-or-later** lisanslıdır ([LICENSE](LICENSE)).

## Hazır sürümü indir (v3.0)

Derlemekle uğraşmak istemiyorsan **[Releases](https://github.com/notrexa/Neon-Riptide-VI/releases/latest)**'ten
`NeonRiptideVI-v3.0.zip`'i indir, bir klasöre çıkar ve `NeonRiptideVI.exe`'yi aç. İçinde launcher
(`NeonRiptideVI.exe`), katman (`victory.exe`), AMD FidelityFX ve Intel XeSS dosyaları ve kapalı olarak MFG Unlocker ile OptiScaler var. Oyun dosyası ve NVIDIA dosyası içermez.

## Ek dosyalar ve modlar (isteğe bağlı)

Bunlar başkalarına ait. **v3.0 zip'inde** AMD FidelityFX ve Intel XeSS dosyaları hazır geliyor; MFG Unlocker 1.7.2 ve
OptiScaler 0.9.5 de `Modlar\` klasöründe **kapalı** olarak duruyor (resmî sürümlerin değiştirilmemiş kopyaları,
lisanslarıyla). Açmak için dosyalarını **`NeonRiptideVI.exe` ile `victory.exe`'nin bulunduğu klasöre** kopyala;
launcher Oyna'ya basınca bulduklarını oyuna kendisi yükler. Kaynaktan derliyorsan hepsini aşağıdaki sayfalardan indir.

| Ne | Ne işe yarar | Nereden | Nereye / hangi adla |
|---|---|---|---|
| **AMD FidelityFX SDK** | FSR kare üretimi (her kartta) | [GPUOpen-LibrariesAndSDKs/FidelityFX-SDK](https://github.com/GPUOpen-LibrariesAndSDKs/FidelityFX-SDK/releases) | `Kits/FidelityFX/signedbin/` içindeki `amd_fidelityfx_loader_dx12.dll` ve `amd_fidelityfx_framegeneration_dx12.dll` → `fsr\` klasörü |
| **MFG Unlocker** (MIT) | RTX 20/30'da DLSS çoklu kare üretimi | [dashdogy/MFG-Unlocker](https://github.com/dashdogy/MFG-Unlocker) | `MFGUnlocker.dll` adıyla. **`winmm.dll` adıyla koyma**: Windows onu launcher'a da yükler ve launcher bozulur. |
| **Intel XeSS SDK** | MFG Unlocker'ın XeSS kare üretimi yolu | [intel/xess](https://github.com/intel/xess/releases) | `bin/libxess_fg.dll` ve `bin/libxell.dll` → `RTXMFG-XeSS\` klasörü |
| **OptiScaler** (GPL-3.0) | Büyütücü değiştirme, FSR/XeSS kare üretimi | [optiscaler/OptiScaler](https://github.com/optiscaler/OptiScaler) | `winhttp.dll` adıyla. **`version.dll` / `dxgi.dll` / `winmm.dll` adıyla koyma** (launcher'ı bozar), `OptiScaler.dll` adıyla da çalışmaz. |
| **DLSS Enabler** (MIT) | DLSS'i olmayan kartlarda DLSS çağrılarını FSR/XeSS'e çevirir | [artur-graniszewski/DLSS-Enabler](https://github.com/artur-graniszewski/DLSS-Enabler) | OptiScaler ile birlikte gelir; yükleyicisini `winhttp.dll` adıyla koy (başka adla "Proxy has an incompatible file name" der) |
| **fakenvapi** (MIT) | Reflex / NVAPI taklidi (OptiScaler ile) | [optiscaler/fakenvapi](https://github.com/optiscaler/fakenvapi) | `nvapi64.dll`, aynı klasöre |
| **NVIDIA Streamline** | DLSS (yalnızca Series X) | [NVIDIA Streamline](https://github.com/NVIDIAGameWorks/Streamline/releases) | Launcher'da Grafik → DLSS → Streamline klasörü |

> Üçüncü taraf modlar imzasızdır ve bu projenin parçası değildir; sorun çıkarsa önce onları kaldır.

## Bu sürümde neler var

Ayrıntılı liste: [GUNCELLEMELER.md](GUNCELLEMELER.md). Sistemin nasıl çalıştığı: [SISTEM.md](SISTEM.md).

- **v3.0:** ilk derlenmiş sürüm. F1 oyun menüsü ekrana göre büyüyor ve üstünde banner var; sağ kart artık taşmıyor.
  OptiScaler / DLSS Enabler da yalnızca oyuna yükleniyor, launcher'ı kapatmıyor.
- **v2.4:** yeni logo, simge ve banner; launcher Ana sayfasında GitHub güncellemeleri.
- **v2.3 · Neon Riptide VI:** yeni isim; Profiller sekmesi (kayıtlı ayarlar), katman seçimi (bizim / VIctory-NVIDIA / ikisi bir arada), ortak bellek denemeleri (kart pencereleri, küçük gönderimleri birleştirme, CPU yığını), performans paketi "Test D", MFG Unlocker gibi modlar yalnızca oyuna yükleniyor, takılma önleme: katman ya da ayar değişince shader'lar oyundan önce bir kez çevriliyor.
- **v2.2:** Series S'te FSR çökmesi giderildi (yalnızca Kalite), F1 menüsü launcher küçültülmüşken de açılıyor, VIctory-NVIDIA'dan gölgelendirici ve yüz düzeltmeleri, yoğun şehirde GPU takılmalarını kaldıran adım sınırı, 4 GB kart profili. Oyna artık oyunu hemen başlatıyor.

- **Yeni katman tabanı:** [readmet3xt-lab/foxhound](https://github.com/readmet3xt-lab/foxhound) (0.2.0-pre.4).
  Sahne geçişinde donmayı önleyen yumuşak görünümler, daha ucuz tanımlayıcı eşitlemesi, oyun açıkken okunan
  klavye/fare dosyası. v1'deki düzeltmelerimiz bu tabana taşındı.
- **FSR Kare Üretimi (deneysel):** AMD FidelityFX Frame Generation'ı kendimiz ekledik; her ekran kartında çalışır
  (RTX 3060 dahil). Ekrandaki FPS yaklaşık iki katına çıkar. `VICTORY_FRAMEGEN=fsr`.
- **Yeni launcher tasarımı:** 80'ler Miami gecesi teması, sayfalara ayrılmış ayarlar, "Yeni altyapı" sayfası.
- **Oyun içi menü (F1):** oyunun üstünde açılır; kamera/fare ve öncelik anında, görüntü ayarları tek tuşla yeniden
  başlatınca uygulanır.
- **v2.1: FSR / DLSS modları** (Yerel AA, Kalite, Dengeli, Performans, Ultra performans), FSR ya da DLSS kare
  üretimi ve **foxhound'un ayarları** (pencere, kare hızı, yerel 1440p, kart belleği sınırı, öncelik, teşhis
  derlemesi).

<p align="center"><img src="docs/vl3060/launcher-grafik.png" alt="Grafik sayfası: FSR / DLSS modları" width="760"></p>
<p align="center"><img src="docs/vl3060/oyun-ici-menu.png" alt="Oyun içi F1 menüsü" width="620"></p>

## Klasörler

| Klasör | İçerik |
|---|---|
| `apps/`, `crates/` | Katman (`victory.exe`): foxhound + bizim düzeltmeler + FSR kare üretimi |
| `crates/victory-gpu/src/streamline/fsr.rs` | FSR kare üretimi |
| `launcher-3060/` | Kendi launcher'ımız (Rust, egui) |
| `launcher/` | foxhound'un kendi launcher'ı (C#), karşılaştırma için |
| `docs/README-foxhound.md` | foxhound'un özgün açıklaması |

## Derleme

Gerekenler: Windows 10/11 x64, AVX2'li işlemci, Shader Model 6.6 ve mesh shader destekli D3D12 kartı, Rust araç
zinciri (`rust-toolchain.toml`) ve MSVC C++ Build Tools.

```powershell
git clone -b v2 https://github.com/voyagotest/VIctory-Launcher-3060.git
cd VIctory-Launcher-3060
# Katman
cargo build --release --locked -p victory --target-dir target/dist
# Launcher
cd launcher-3060
cargo build --release
```

Sonra `target\dist\release\victory.exe` ile `launcher-3060\target\release\victory-launcher.exe`'yi aynı klasöre
koy (launcher'ın adını `VIctory-Launcher.exe` yapabilirsin) ve launcher'ı aç. Oyun klasörü ve önbellek yolları
otomatik bulunur.

### FSR kare üretimi için

[AMD FidelityFX SDK](https://github.com/GPUOpen-LibrariesAndSDKs/FidelityFX-SDK/releases) 2.x'i indir,
`Kits/FidelityFX/signedbin/` içindeki `amd_fidelityfx_loader_dx12.dll` ve
`amd_fidelityfx_framegeneration_dx12.dll` dosyalarını `victory.exe`'nin yanındaki `fsr\` klasörüne koy
(başka yer için `VICTORY_FSR_DIR`). Sonra launcher'da **Yeni altyapı → FSR kare üretimini aç**.

## Profiller

| Profil | Ne için |
|---|---|
| Bu PC için | RTX 3060 / Ryzen 5 3500X / 16 GB'ta test edilen ayarlar (960×540 iç çözünürlük, küçük doku paketleri) |
| RTX 4060 / i5-13400F | 8 GB kart, 32 GB RAM: Series S, FSR4 ile 1080p (henüz denenmedi) |
| Orijinal (pareto) | Hiçbir şey değiştirilmeden |
| Özel | Kendi ayarların |

## Teşekkürler

[Marvisak/VIctory](https://github.com/Marvisak/VIctory), [readmet3xt-lab/foxhound](https://github.com/readmet3xt-lab/foxhound),
[DoubleGhosty/cool_fox](https://github.com/DoubleGhosty/cool_fox) ve AMD FidelityFX SDK.
