<p align="center">
  <img src="docs/victory-launcher-3060-logo.png" alt="VIctory Launcher 3060" width="220">
</p>

<h1 align="center">VIctory Launcher 3060</h1>

<p align="center"><b>Düşük sistemde akıcı oynatmak.</b><br>
RTX 3060 · Ryzen 5 3500X · 16 GB RAM için ayarlar ve düzeltmeler.</p>

<p align="center"><img src="docs/victory-launcher-3060-banner.png" alt="VIctory Launcher 3060" width="720"></p>

## Bu sürümde neler var

- Bellek dolunca çökme yerine bekleyip yeniden deneme (3 saniyeye kadar)
- Dokuların küçük paketlerle yüklenmesi, menüdeyken hızlı yükleme (`VICTORY_TEXTURE_QUIET_DRAWS`)
- Doku yükleme miktarının RAM ve ekran kartı belleğine göre kendiliğinden azalması
- Bake adımı için ayarlanabilir sınır (`VICTORY_BAKE_STAGE_MB`)
- Oyunun kendi donma korumasının kapatılması (açık kalsın istenirse `VICTORY_HANG_WATCHDOG=1`)
- Klavye + fare desteği (`VICTORY_MOUSE=1`, Alt imleci serbest bırakır)

Bu sürüm [DoubleGhosty/cool_fox](https://github.com/DoubleGhosty/cool_fox) üzerine kuruludur. Aşağıdaki bölümler o projenin açıklamasının Türkçe çevirisidir.

---

## cool_fox

Xbox Series (Scarlett / GDK) x64 programlarını Windows'ta D3D12 üzerinde doğrudan çalıştırmak için deneysel bir uyumluluk katmanı ve gölgelendirici (shader) çeviri çalışma ortamı (AMD Radeon ve NVIDIA GeForce).

> **Yasal not:** Bu depoda telif hakkıyla korunan hiçbir oyun kodu, anahtar, oyun dosyası ya da çalıştırılabilir dosya yoktur. Üçüncü taraf yazılım sağlamaz ya da onlara bağlantı vermez; konsol korumalarının aşılmasını anlatmaz ya da teşvik etmez. Yalnızca çalıştırmaya yasal hakkınız olan yazılımlarla kullanın. Buradaki tüm özgün kod **GPL-3.0-or-later** lisanslıdır ([LICENSE](LICENSE) ve [docs/asset-policy.md](docs/asset-policy.md)).

---

## Öne çıkan özellikler ve son iyileştirmeler

- **Pareto bellek yönetimi ve 32 GB RAM desteği:** Ekran kartı belleği için uyarlanabilir sınırlar; 16–32 GB'lık sistemlerde WDDM bellek tükenmesini (`0x8007000E`) önler.
- **Pipeline ve tanımlayıcı (descriptor) kararlılığı:**
  - Başlatıcılarda `VICTORY_PIPELINE_WAIT_MS=0` ve `VICTORY_LIBRARY_STORE_LATER=1`: 500 ms'lik kare takılmalarını ve pipeline kitaplığı kaydederken yaşanan 200 ms'den uzun duraklamaları giderir.
  - Çökmeye dayanıklı pipeline iş kuyruğu (`Pending::make_with`): başarısız bir çeviri, bekleyen iş parçacıklarını asla kilitlemez.
  - `submit_split` ile tanımlayıcı yuvalarının dinamik olarak bırakılması (`list::tables_done`) ve `alias_of` referanslarının sabitlenmesi (`Held` koruması): eşzamansız doku paylaşımında yuva tükenmesini ve serbest bırakılmış belleğin kullanılmasını önler.
  - DirectStorage ara belleklerinin temizlenmesi ve boştaki liste/yükleme belleğinin kırpılması (`VICTORY_LIST_IDLE_TRIM_S`).
  - Bindless heap kök imza bayrakları (`CBV_SRV_UAV_HEAP_DIRECTLY_INDEXED`, `SAMPLER_HEAP_DIRECTLY_INDEXED`) artık açılışta test ediliyor ve desteklemeyen sürümlerde kullanılmıyor; eski D3D12 sürümlerindeki "Unsupported bit-flag set" hatalarını giderir.
  - Toplu gölgelendirici çevirici (`victory shaders`) hataları gölgelendirici başına yakalar; tek bir hata artık tüm çeviriyi durdurmaz.
- **Gölgelendirici ve ışın izleme düzeltmeleri:**
  - Gölgelendirici LOD yuvası düzeltmesi: dizi doku koordinatı sorgularında kullanılmayan LOD yuvaları tanımsız bırakılır, böylece DXIL doğrulamasından geçer.
  - Wave32 kademeli dönüştürme, kapsamı sınırlı su altı gölgelendiricisi dönüştürmesi ve ışın izleme BVH tanımlayıcıları için dinamik görünüm adresi tamponu (`SLOT_VIEW_ADDRESSES`).
  - Voksel görünürlüğünde wave64 maske kaynağının kurtarılması ve blendshape'lerin çalıştırma öncesi hazırlanması.
- **NVIDIA ve video eşitleme:** Çözülen video karelerinin kopyaları için eşzamanlı aktarım (NVIDIA uyumluluğu için başlatıcılarda varsayılan olarak `VICTORY_THIN=0`, `VICTORY_JOIN_PARTS=0`) ve sabit ortam ışığı (`VICTORY_AMBIENT=constant:0.8`).
- **Wine / Proton ve DXIL sağlamlığı:** `vkd3d-shader` için kodla üretilen kök imzalar, tek giriş noktalı DXIL döngü yapısı ve 256 MiB'lık pipeline iş parçacığı yığını.
- **Özel çözünürlük, ölçekleme ve kare hızı:**
  - `VICTORY_OUTPUT=1920x1080` (ya da `2560x1440`) ve `VICTORY_RENDER_SCALE=0.667..1.0`.
  - `VICTORY_FRAME_INTERVAL_MS=16.667` (60 FPS) ya da `8.333` (120 FPS); oyun içi zamanlama 1.00x hızda kalır.
- **Çizici portları (performans):**
  - `VICTORY_PORT_GUARD=1` ve `VICTORY_PORT_JOURNAL=1` başlatıcılarda artık varsayılan olarak açık: yazma korumasının kilidinin paylaşılması ve günlüğün bölünmesi, test edilen tüm ekran kartlarında karede 2–5 ms kazandırır.
  - `VICTORY_PORT_CONSTANTS=1` ve `VICTORY_PORT_CBV=1`, 8 GB'lık NVIDIA kartlarda kararlılık için isteğe bağlı kalır. AMD kullananlar tüm portları açan `Play-VIctory-AMD.cmd`'yi kullanmalı.
  - `VICTORY_LEVELS_ON_DEMAND=1` varsayılan olarak açık: ekran kartı belleği yalnızca oyunun gerçekten tuttuğu doku seviyeleri için ayrılır; 3 GB'a kadar VRAM tasarrufu sağlar.

---

## Nasıl çalıştırılır

### Gereksinimler
- Windows 10/11 x64
- AVX2 destekli işlemci
- Shader Model 6.6 ve Mesh Shader destekli Direct3D 12 ekran kartı
- Rust araç zinciri (`rust-toolchain.toml`) ve MSVC C++ Build Tools (Windows SDK ile birlikte)

### Kaynaktan derleme

```powershell
git clone https://github.com/voyagotest/VIctory-Launcher-3060.git
cd VIctory-Launcher-3060
cargo build --release --locked -p victory
```

### Başlatma

```powershell
$env:VICTORY_GAME_DIR = 'D:\oyunun\klasoru'
.\Play-VIctory.cmd
```

AMD Radeon kartlar için (RX 7000 ve üstü, 16 GB+ VRAM), tüm çizici portları açık:

```powershell
.\Play-VIctory-AMD.cmd
```

4 GB VRAM'li kartlar ya da az belleği olan sistemler için:

```powershell
.\Play-VIctory-4GB.cmd
```

| Başlatıcı | Hedef | Çizici portları | Not |
|---|---|---|---|
| `Play-VIctory.cmd` | NVIDIA + AMD, 8 GB+ | 6, 7 açık; 1, 5 isteğe bağlı | Tüm kartlar için güvenli varsayılan |
| `Play-VIctory-AMD.cmd` | AMD 16 GB+ | 1, 5, 6, 7 hepsi açık | En yüksek performans; topluluğun önde gelen sürümlerindeki tüm portlar |
| `Play-VIctory-4GB.cmd` | 4 GB VRAM | 6, 7 açık; 1, 5 kapalı | Series S profili, küçültülmüş kart tamponları |
| `scripts\play.ps1` | Teşhis | 6, 7 açık; `-Safe` kapatır | Tam kayıt; ışın izleme için `-RayTracing` |

### Teşhis ve önceden hazırlama

```powershell
copy victory.example.toml victory.toml      # yerel yolları bu deponun dışında ayarlayın
cargo build --locked --profile diag -p victory --features diagnostics
scripts\play.ps1 -Exe <calistirilabilir_dosyanin_yolu>
```

`scripts\play.ps1 -Safe` yeni deneysel yolları kapatır; `-RayTracing` ışın izlemeli dolaylı aydınlatmayı açar.

Gölgelendiricileri önceden çevirmek ya da önbellekteki pipeline'ları önceden hazırlamak için:

```powershell
target\diag\victory.exe shaders <arsiv_yollari>
target\diag\victory.exe warm --used
```

`warm`, bir oyun pipeline'ları kaydedene kadar hazırlayacak bir şey bulamaz
(`scripts\play.ps1 -Exe <yol> -Record`). Bazı ayarlar gölgelendirici
önbelleğinin anahtarına dahildir; bu yüzden iki komut da oyunun kullandığı
ayarları görmelidir: oyundakiyle aynı `-Safe`, `-RayTracing` ve `-More`
seçenekleriyle `scripts\play.ps1 -Warm` ve `scripts\play.ps1 -Shaders <arsiv_yollari>`
olarak çalıştırın.

Komutlar, hata ayıklama ayarları ve teknik notlar [docs/README-fxceless.md](docs/README-fxceless.md) ve [docs/findings.md](docs/findings.md) dosyalarında anlatılıyor. Her `VICTORY_...` ortam değişkeni ayrıca kaynak kodda okunduğu yerde açıklanıyor.

---

## Performans ayarı (çizici portları)

Her çizici portu, işlemcinin karede yaptığı bir iş türünü ortadan kaldırır. Portlar önce AMD'de test edilir; belleği az olan NVIDIA kartlarda sınır durumları olabilir.

| Port | Ayar | Ne yapar | Kazanç | Varsayılan |
|---|---|---|---|---|
| 1 | `VICTORY_PORT_CONSTANTS=1` | Oyunun 174 MB'lık sabitler belleği kart tarafından yerinde okunur; yükleme ya da doldurma yapılmaz | ~6 ms, karede ~17 MB daha az kopya | Kapalı (8 GB NVIDIA: C++ istisnası #15) |
| 5 | `VICTORY_PORT_CBV=1` | Sabit tamponlar ham bayt olarak okunur; karede ~22.000 doldurma işi kalkar | ~4,7 ms | Kapalı (8 GB NVIDIA: kaybolan yüzeyler) |
| 6 | `VICTORY_PORT_GUARD=1` | Yazma korumasının kilidi hatalar ve yenilemeler arasında paylaşılır; her 64 KiB blok için tek talep | ~2 ms | **Açık** |
| 7 | `VICTORY_PORT_JOURNAL=1` | Günlük notları kendi kilitleriyle 64 parçaya bölünür; bellekler gönderim anında eşitlenir | ~1–3 ms | **Açık** |
| RT | `VICTORY_PORT_RT=1` | Işın izleme gönderim sırası iyileştirilir; doldurmalar kopyalardan aktarılır | Işın izleme açıkken 15–61 ms'lik takılmaları kaldırır | Kapalı |

Diğer performans ayarları:
- `VICTORY_LEVELS_ON_DEMAND=1`: ekran kartı belleği yalnızca oyunun tuttuğu doku seviyeleri için ayrılır (3 GB'a kadar VRAM tasarrufu)
- `VICTORY_THIN=1`: liste çağrıları oyunun iş parçacıklarında çalıştırılmak yerine kaydedilir (AMD'de kararlı; NVIDIA'da kafa derisi çizilmeyebilir)
- `VICTORY_JOIN_PARTS=8`: gönderim parçaları 8 iş parçacığında birleştirilir
- `VICTORY_UPLOAD_AHEAD=1`: dokular oyun istemeden önce tahminle yüklenir
- `VICTORY_CARD_BUFFERS_MIN_KB=64`: kart tarafındaki tampon kopyalarının en küçük boyutu (düşük değer = kartta daha çok tampon)
- `VICTORY_CARD_STEPS=2`: tampon doldurma işleri işlemciyi bekletmek yerine ekran kartında yapılır

---

## Mimarinin öne çıkanları

- **Kaydedilen komut listeleri (`VICTORY_THIN`):** Liste çağrıları oyunun iş parçacıklarında kaydedilir ve çevirisi ayrı iş parçacıklarına dağıtılır.
- **Paralel gönderim hazırlığı (`VICTORY_ASYNC_SUBMIT`, `VICTORY_JOIN_PARTS`):** Kare hazırlığı, AVX2 karşılaştırmaları, tanımlayıcı kayıtları ve geri aktarımlar paralel yapılır ve gönderim sırasına göre birleştirilir.
- **Yazma koruması aktarımı (`VICTORY_RELAY`, `VICTORY_LAND`):** Ekran kartının yazdığı tamponlar, ayrı bir aktarım iş parçacığında yalnızca değişen dword'ler okunarak geri alınır.
- **Kartta tampon doldurma (`VICTORY_CARD_STEPS`):** Kartta duran verilere bağlı tampon doldurma işleri işlemciyi bekletmek yerine ekran kartında çalışır.
- **Ayrı doku kopyalama kuyruğu ve geri okuma:** Dokular ayrı bir kopyalama kuyruğunda yüklenir; ekran kartının yazıp işlemcinin okuduğu dokular düzgünce geri kopyalanır.
- **Kare kaydı ve tekrar oynatma:** `VICTORY_RECORD` ile geçiş başına zamanlama ve gölgelendirici çeşitlerinin karşılaştırılması ([docs/replay.md](docs/replay.md)).

---

## Topluluk ve Portwatch

[portwatch-vi.xyz](https://portwatch-vi.xyz/#top) sitesi uyumluluk katmanlarını ilerlemelerine göre sıralıyor. Kasım 2026 itibarıyla önde gelen açık kaynak sürümler ve öne çıkan teknikleri:

| Proje | Hedef kart | Buraya alınan teknikler |
|---|---|---|
| [Belobug](https://github.com/Belobug/VIctory-Belobug-AMD) | AMD | PORT_CBV, PORT_CONSTANTS, PORT_GUARD, PORT_JOURNAL, ortam ışığı, pipeline iş parçacıkları |
| [Kelvaroq](https://github.com/stellarr-studio/kelvaroq) | NVIDIA | Birleşik bellek katmanı, eşzamansız gösterim, amplification üzerinden mesh, değişen sayfa sorguları |
| [DexNom](https://github.com/DexNom/VIctory) | AMD | Işın izleme, seyrek dokular, paralel prelude'lar, FSR 4.1.2 |
| [fxceless/victory-fork](https://github.com/fxceless/victory-fork) | NVIDIA | Gölgelendirici temizleme geçişleri, isteğe bağlı doku seviyeleri, arama önbelleği, eşzamansız gönderim |
| [avatarmanz](https://github.com/avatarmanz/VIctory-7900XTX) | AMD | Çok iş parçacıklı kayıt, çizici portları, kare kaydı ve tekrar oynatma |

Bu projelerden henüz `cool_fox`'a alınmamış, üzerinde çalışılan teknikler:
- **Birleşik bellek katmanı** (Kelvaroq): ekran kartının okumalarını kopya yapmadan doğrudan oyun belleğinden karşılar; karedeki kopyaları 100 MB'ın üstünden 8 MB'ın altına indirir.
- **Eşzamansız gösterim** (Kelvaroq): 2 kareye kadar önden çalışır; işlemcinin gönderimini ekran kartının işi bitirmesinden ayırır.
- **Tanımlayıcı tablosu yamalama** (Belobug): karede ~600.000 yuvayı taramak yerine yazılan yuvaları yazma anında bildirir.
- **Amplification aşamasıyla mesh çizimi** (Kelvaroq): dolaylı çizim sınırlama geçişini ortadan kaldırır.

---

## Emeği geçenler ve kaynak proje

Bu depo, VIctory ekosistemindeki pek çok katkıcının çalışması üzerine kuruludur; commit geçmişi ve emek sahipleri korunmuştur:

- **[VIctory](https://github.com/Marvisak/VIctory)**, Marvisak ve katkıcılar: yükleyici, HLE servisleri, D3D12 arka ucu ve gölgelendirici yeniden derleyicisi.
- **[fxceless/victory-fork](https://github.com/fxceless/victory-fork)**: temel sürüm ve kaynak projeye gönderilen değişiklikler.
- **codec-d / CGBJ**: `cool_fox` çalışma ortamı ve pareto bellek yönetimi mimarisi.
- **[avatarmanz/VIctory-7900XTX](https://github.com/avatarmanz/VIctory-7900XTX)**: çok iş parçacıklı komut listesi kaydı, kare hızı kilidinin açılması ve çizici portları.
- **[DexNom/VIctory](https://github.com/DexNom/VIctory)**: ışın izleme düzeltmeleri, küp gradyanları, seyrek dokular ve Wave64/DXIL geçişleri.
- **[Belobug/VIctory-Belobug-AMD](https://github.com/Belobug/VIctory-Belobug-AMD)**: ortam ışığı, pipeline iş parçacıkları ve tamsayı hedef karıştırma korumaları.
- **[FQY55kai/ZJOU-VICTORY](https://github.com/FQY55kai/ZJOU-VICTORY)**, **[myokex/victory-amd](https://github.com/myokex/victory-amd)**, **Geckomacabre** ve **cxy0072019-sketch**.
- **[XCL](https://github.com/ivall/xcl)** (GPL-2.0-only) yalnızca başvuru kaynağı olarak incelendi; XCL'den hiçbir kod alınmadı.

---

## Lisans

GPL-3.0-or-later. Bkz. [LICENSE](LICENSE) ve [docs/asset-policy.md](docs/asset-policy.md).
