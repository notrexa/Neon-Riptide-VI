# Neon Riptide VI (v4.0) — Gelişme Belgesi

> **Son güncelleme:** 2 Aralık 2026  
> **Depo:** `notrexa/Neon-Riptide-VI` (dal `v4`)  
> **Lisans:** GNU General Public License v3.0 (or later)

Bu belge, GTA VI Xbox Series (v1.0.2.1, TitleId `7952987A`) sürümünü düşük ve orta seviye bir PC'de akıcı ve kararlı oynatmak için yapılan tüm uyumluluk katmanı, motor yaması, launcher ve profil çalışmalarını özetler.

---

## 1. Hedef Donanım ve Sistem

| Bileşen | Ana Test Sistemi | Alternatif Hedef (denenmedi) |
|---|---|---|
| **Ekran kartı** | NVIDIA GeForce RTX 3060 12 GB (Resizable BAR açık) | RTX 4060 8 GB |
| **İşlemci** | AMD Ryzen 5 3500X (6 çekirdek / 6 iş parçacığı) | Intel i5-13400F (16 iş parçacığı) |
| **Bellek / Disk** | 16 GB DDR4 + 48 GB sabit sayfa dosyası + NVMe SSD | 32 GB DDR4 |
| **İşletim sistemi** | Windows 11 x64 | Windows 11 x64 |

---

## 2. Mimari Temel: Neden İşlemci Darboğazı Yaşanıyor?

- **Xbox Series S/X (Birleşik Bellek / UMA):** CPU ve GPU aynı fiziksel GDDR6 belleği paylaşır. CPU'nun yazdığı veriyi GPU sıfır kopyalama maliyetiyle okur; GPU'nun yazdığını CPU yine kopyalamadan okuyabilir.
- **PC (Ayrık Bellek + PCIe):** Sistem RAM'i (16 GB DDR4) ile ekran kartı VRAM'i (12 GB GDDR6) fiziksel olarak ayrıdır. Oyun (`game_scarlett_master.exe`) hâlâ birleşik bellekte olduğunu varsaydığı için uyumluluk katmanı (`victory.exe`) her karede:
  1. Windows `GetWriteWatch` ile değişen CPU sayfalarını yakalayıp GPU tarafına kopyalar,
  2. Xbox tiling düzenindeki dokuları açıp VRAM'e yükler,
  3. GPU'nun yazdığı tamponları CPU okuyabilsin diye geri kopyalar,
  4. Konsolun 16 izlekli iş yüküyle birlikte DX12/DXIL çevirisini yürütür.
- **Sonuç:** RTX 3060 GPU kullanımı %20–32 bandında beklerken, asıl darboğaz 6 izlekli Ryzen 5 3500X ve 16 GB RAM üzerindeki hazırlık/kopya/kilit/çizim sayısı yüküdür. Çözüm ekran kartını değil, **işlemcinin her karede yaptığı işi** azaltmaktır.

---

## 3. Uyumluluk Katmanı (`foxhound` → `victory.exe`) Gelişmeleri

Taban: `readmet3xt-lab/foxhound` (`0.2.0-pre.4`, GPL-3.0). Üzerine eklenen tüm kararlılık, görüntü ve hız iyileştirmeleri:

### 3.1 Çökme ve Kararlılık Düzeltmeleri
- **`quiet_budget` `clamp(min > max)` paniği giderildi (`draw.rs`):** Kare başına doku yükleme bütçesi 256 MB'ın üzerine çıktığında (`384 MB` gibi) oluşan alt-üst sınır paniği (`0xC0000409`) düzeltildi ve birim testi (`a_quiet_frame_never_takes_less_than_its_stage`) eklendi.
- **Oyunun kendi donma koruması kapatıldı (`hang_watchdog.rs`):** 30 sn kare ilerlemezse sıfır adrese yazıp kapatan kontrol bayt kontrollü olarak etkisizleştirildi (`VICTORY_HANG_WATCHDOG=1` ile açılabilir).
- **Bellek dolunca çökme yerine bekleme + uyarlanabilir doku bütçesi:** `E_OUTOFMEMORY` yerine bekleme/kısma, menü/yükleme ekranında kontrollü hızlanma.
- **`VICTORY_TEXTURE_CATCHUP=1` kaldırıldı:** 16 GB RAM'de ani doku sıçramasına ve bellek sıkışmasına yol açtığı için Hız paketi (`perf_pack`) içinden çıkarıldı.

### 3.2 Leila Yamalarından Taşınan 16 İyileştirme (`tshadofr/Leila`, GPL-3.0)
| Yama | Açıklama | Etki |
|---|---|---|
| **Eşli `wave64` öykünmesi (`0008`)** | Bir 32 şeritli host dalgasının iki konsol şeridini çalıştırması (8/8 birim testi geçti) | Önceden reddedilen `wave64` hesaplama gölgelendiricileri NVIDIA'da çevrilip DXIL doğrulamasından geçer |
| **Açık su + VRAM havuz kapısı (`0004`)** | `CS_TransmissionVolumetrics_GenerateTiles` için dalga-tile yuva düzeltmesi + `VICTORY_POOL_GATE` | Açık sudaki 16×16 koyu blokları ve kontrolsüz 64 MB doku bloğu taşmasını önler (`VICTORY_WATER_TILE_SLOTS` önbellek anahtarında) |
| **16 GB RAM iade işçisi (`0012`)** | Kullanılabilir RAM 8 GB altına inince kullanılmayan sayfaları yumuşak parçalarla Windows'a geri verir (`VICTORY_TRIM_BELOW_MB`) | Uzun oturumlarda sistem takasını azaltır |
| **Pipeline kütüphanesi (`0006`)** | Statik örnekleyicileri cihaz başlangıcıyla eşleşen pipeline'lar önbellekten yüklenir | Dakikalar süren oyun içi derleme takılmalarını ve siyah ara sahneleri azaltır |
| **Bekleyen doku slotları & 8 GB VRAM (`0022`)** | Yüklenmeyi bekleyen doku slotları yeşil/siyah yerine nötr gri okunur; render target bütçesi daha erken oturur | Yeşil/siyah doku lekelerini ve VRAM tıkanmasını azaltır |
| **CPU kilit ve tazeleme hızlandırmaları (`0007`, `0010`, `0026–0030`)** | Toplu tazeleme kontrolleri, 15 sn'de bir tarama (`VICTORY_SWEEP_EVERY_MS`), küçük kopya/doldurmalarda beklemesiz devam (`VICTORY_PLACED_TITLE=1`, `VICTORY_FILL_TITLE=1`), AVX2 karşılaştırma, kelime kelime yazma izleme, boş tazelemeleri baştan eleme | Gönderim beklemesini ve CPU tarama yükünü düşürür; log'a `p95`/`p99` kare süreleri ekler |
| **Görüntü & ayna düzeltmeleri (`0021`, `0023–0025`)** | Parlak zeminlerdeki beyaz karıncalanma giderildi, aynalardaki siyah odalar aydınlatıldı, NaN/Inf/negatif ışık temizliği ve derinlik okuma düzeltmesi eklendi | İç mekân/ayna görüntüsünü düzeltir |

### 3.3 Geri Kopyalama ve Write-Watch İyileştirmeleri
- **Bellek sınıfına göre geri kopyalama (`VICTORY_UNIFIED_BACK`, `VIctory-NVIDIA` `c4a7a7be`'den uyarlandı):**
  - `xmem.rs` üzerinden gelen koruma bitleriyle her bellek aralığının sınıfı (`gpu-ro`, `wc`, `coherent`, `noncoherent`, `cpu-only`, `unknown`) izlenir (`shadow.rs`, birim testi geçti).
  - Hız paketinde `VICTORY_UNIFIED_BACK=wc,coherent,cpu-only,unknown` uygulanır; oyunun CPU'dan okumadığı `noncoherent` / `gpu-ro` GPU yazıları RAM'e geri kopyalanmaz.
- **`watch.rs` tek geçişli tarama ve kilit azaltma (50/50 test geçti):**
  - `ask_once` + `ask_run_all` ile çift write-watch sorgusu tek geçişe indirildi.
  - Atomik `KEPT` bayrağıyla `ask_ahead`, `ask_ahead_done`, `ask_once_end`, `wrote` yollarında gereksiz `journal` kilidi alımı kaldırıldı.
  - `merge_ranges` + `ahead_contains` ile $O(N)$ tarama yerine $O(\log N)$ ikili arama getirildi.

### 3.4 Hydra Bayt Kontrollü RAGE 9 LOD & Motor Kalitesi Yamaları (`ToLIManl/VIctory-Hydra`, GPL-3.0)
- `victory-loader` içine `patch.rs` ve `engine.rs` eklendi (**9/9 birim testi geçti**). Her yama yazılmadan önce oyun (`1.0.2.1`) baytlarıyla birebir doğrulanır; uyuşmazsa `Differs` raporlayıp dokunmaz.
- Desteklenen anahtarlar:
  - Çizim / LOD: `VICTORY_LOD_SCALE`, `VICTORY_SMALL_CULL`, `VICTORY_VEHICLE_LOD_BIAS`, `VICTORY_WORLD_DIST_SCALE`
  - Gölge / bitki / sis: `VICTORY_LOW_SHADOWS`, `VICTORY_SHADOW_CASCADES`, `VICTORY_SHADOW_DIST`, `VICTORY_GRASS_SHADOWS`, `VICTORY_SHADOW_EXTRAS`, `VICTORY_TREE_QUALITY`, `VICTORY_TREE_TESS`, `VICTORY_FOLIAGE_TIER`, `VICTORY_TESS_LOW`, `VICTORY_ITER_TIER`, `VICTORY_LOW_VOLUMETRIC`
  - Bellek: `VICTORY_STREAM_POOL_MB`, `VICTORY_RT_POOL_LOW`

---

## 4. Launcher (`NeonRiptideVI`), Kontroller ve Profil Gelişmeleri

- **Tek temiz katman:** `VIctory-NVIDIA` / `İkisi bir arada` katman seçenekleri ve `foxhound`'da karşılığı olmayan ölü env değişkenleri kaldırıldı (eski ayar/profil dosyaları otomatik olarak `Ours` / `foxhound` katmanına düşer; 13/13 test geçti).
- **Grafik sayfası:** Hydra LOD, küçük nesne eleme, araç LOD kaydırma, gölge haritası boyutu (`1536` / `1280` / `1024` / `768`) ve düşük hacimsel sis anahtarları eklendi.
- **Mod çakışma koruması:** Klasörde `MFGUnlocker.dll` ile `winhttp.dll` (DLSS Enabler) birlikte açıksa başlatırken `0xC0000409` uyarısı verilir.
- **Streamline yolu & `low_volumetric` düzeltmesi:**
  - Bozuk Türkçe karakterli yol yerine `%LOCALAPPDATA%\VIctory\nvidia-sdk\Streamline\bin\x64` doğrulandı; DLSS Süper Çözünürlük + Kare Üretimi gerçek anlamda devreye alındı.
  - `VICTORY_LOW_VOLUMETRIC=1` (128 px) iç mekânlarda güneş ışığında beyaz kare bloklar oluşturduğu için önerilen profilde kapalı bırakıldı.
- **GTA PC kontrolleri + `F3` Araba WASD modu (`gameinput.rs` & `settings.rs`):**
  - GTA 5/6 PC düzeni (`Space` zıpla, `Shift` koş, `Ctrl` çömel, `F` araç, `E` etkileşim, `R` doldur, `Q` siper/el freni, `Tab` silah çarkı).
  - **`F3`** tuşu oyun içinde **Araba WASD modunu** açıp kapatır (`W`=gaz/RT, `S`=fren-geri/LT, `A/D`=direksiyon, `Space`=el freni/RB).
  - *Sınır:* `game_scarlett_master.exe` Xbox Series sürümü olduğu için ekrandaki tuş ikonları Xbox simgeleri olarak kalır (PC ikon seti oyunda bulunmaz).
- **Önerilen 3060 / 3500X profili (küçük paketler + Flip Model FG + Hydra LOD):**
  - `display`: `Borderless` (DLSS FG için Flip Model)
  - `upscaler`: `Dlss` (`Performance`), `framegen`: `Dlss`, `framegen_x`: `2` (`RTXMFG-Universal.json` 6X / 20 fps limitinden 2X + `followGame: true`'ya alındı)
  - `rebar_windows`: `Auto`, `card_cpu_heap`: `true`, `coalesce_kb`: `16`
  - Küçük doku paketleri: `texture_stage_mb: 32`, `VICTORY_TEXTURE_STAGE_MS=6`, `VICTORY_TEXSPK_PASS_MS=4`, `VICTORY_STREAM_POOL_MB=1536`, `VICTORY_RT_POOL_LOW=1`
  - Hydra çizim azaltıcıları: `lod_scale: 0.25`, `small_cull: 3.0`, `vehicle_lod_bias: 1.0`, `low_shadows: "1024"`, `VICTORY_SHADOW_CASCADES=2`, `VICTORY_SHADOW_DIST=0`, `VICTORY_GRASS_SHADOWS=0`, `VICTORY_SHADOW_EXTRAS=0`, `VICTORY_TREE_QUALITY=0`, `VICTORY_TREE_TESS=0`, `VICTORY_FOLIAGE_TIER=0`, `VICTORY_TESS_LOW=1`, `VICTORY_ITER_TIER=0`, `VICTORY_WORLD_DIST_SCALE=0.60`

---

## 5. Ölçülen Değişim ve Sıradaki Adımlar

| Metrik (RTX 3060 / 3500X / 16 GB) | Önce | Son Ölçüm (`2 Aralık`) |
|---|---|---|
| Sistem RAM kullanımı | %94 (14,9 / 15,9 GB) | **%84 (13,3 / 15,9 GB)** |
| SSD takas (paging) etkinliği | %30 | **%4** |
| GPU→CPU geri kopyalama / kare | 21,2 MB | **0,6 MB** (`VICTORY_UNIFIED_BACK`) |
| Hydra motor yamaları (`1.0.2.1`) | Yok | **5/5 `Done`** (gölge, LOD, cull, araç LOD, havuz) |
| İç mekân beyaz kare bloklar | `low_volumetric=1` ile vardı | **Giderildi** (`low_volumetric=false`) |

**Sıradaki adımlar:**
1. Yeni `watch.rs` (`ask_once`/`KEPT`) + küçük paketler (`32 MB`, `6 ms`) + Hydra çizim azaltıcıları (`SHADOW_CASCADES=2`, ağaç/bitki/dünya mesafesi) ile `son-calistirma.log` üzerinden çizim sayısı ve `p95`/`p99` kare süresi ölçümü.
2. DLSS 2X (`MFGUnlocker`) ile FSR 3 2X (`VICTORY_FRAMEGEN=fsr`) akıcılık/gecikme karşılaştırması.
3. Orta vadede `foxhound` tabanının `0.2.0-pre.4` → güncel sürüme yükseltilmesi ve RTX 4060 / i5-13400F / 32 GB hedef donanımda test.
