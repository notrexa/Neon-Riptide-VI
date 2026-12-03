# Güncellemeler

[English](CHANGELOG.md) · **Türkçe**

## v4.7.1 · Kullanılmayan RT/BVH havuzu küçültüldü · 4 Aralık 2026

### Katman (`victory.exe`)
- **Kullanılmayan 250 MiB RT/BVH havuzu 16 MiB'a indirildi** (`0x325E763`): yalnızca `VICTORY_RT_POOL_LOW=1` ve BVH stub açıkken (`VICTORY_BVH_STUB` `0` değil, `VICTORY_BVH_BUILDER` `1` değil) uygulanır; yaklaşık 234 MiB boşaltır. Orijinal baytlar `game_scarlett_master.exe` 1.0.2.1 ile doğrulandı.

## v4.7.0 · Launcher düzeltmeleri, 16 GB RAM tasarrufu ve net Antigravity profili · 3 Aralık 2026

### Katman (`victory.exe`)
- **`CPedPopulation` sıfırlama yaması düzeltildi** (21 bayt): yaya yoğunluğu yaması artık reddedilmeden uygulanıyor (`Done`).
- **`VICTORY_BVH_STUB` ve `VICTORY_COPY_SCOPED` varsayılan açık** (`=0` kapatır); işlemci çekirdek politikası açılışta bir kez yazılıyor.

### Launcher (`VIRiptide.exe`)
- **Uzak küçük nesne eleme ve dünya LOD ayarları artık çalışıyor:** oyunun kendi değerleri (eleme 1.0, LOD 0.50) gönderildiği için hiçbir şey değişmiyordu. Eleme hazır ayarları 2.0 / 3.0 / 4.5 (kaydırıcı 1.5–12); LOD kaydırıcısı 0.05–0.45. Eski kayıtlı değerler dönüştürülüyor.
- **Trafik ayarı araç LOD kaydırıcısını ezmiyor:** +3.5 yalnızca kaydırıcı 0'dayken.
- **Gereksiz shader hazırlığı yok:** kare üretimi katı, işlem önceliği ve hızlı çekirdek ayarları değişince shader hazırlığı başlamıyor.
- **Shader hazırlığı `hazirlik-calistirma.log`'a yazıyor**, önceki oyun kaydı korunuyor.
- **Basit moddaki LOD hazır ayarı** yalnızca değerler birebir aynıysa seçili görünüyor.
- **DLSS kare üretimi** Streamline klasörünü her zaman alıyor; İngilizce notlar Türkçeye çevrildi.
- **Yeni: "16 GB RAM tasarrufu (LITE)"** (VIctory-LITE'tan): daha küçük gölge pencereleri ve daha erken doku yüklemesi (`VICTORY_WINDOW_KB=512`, `VICTORY_WINDOW_TAILS=1`, `VICTORY_EARLY_TEXTURES_MS=100`); shader hazırlığı gerektirmiyor.
- **Antigravity profili:** net görüntü geri geldi (DLSS Dengeli, ağaçlar ve 1024 px gölgeler açık, `MIP_BIAS` yok), %50 dünya LOD, %25 trafik/yaya, `VICTORY_RT_POOL_LOW=1`.
- Kenar çubuğunda sürüm ve git derleme numarası görünüyor.

## v4.6 · Foxhound 0.8.3.5 & Mandy CPU Portları · 3 Aralık 2026

### Katman (`victory.exe`)
- **Boşa çalışan RT BVH kurucu CPU yükünü atlama (`VICTORY_BVH_STUB=1`, `foxhound v0.8.3.5` / PR #418):** Ray-tracing kapalıyken `XboxBvhBuilder.dll` içindeki 8 yapı kurma/kopyalama/doğrulama çağrısını atlar; kare başına binlerce atılan BVH dispatch ve CPU upload belleği ayırmasını engeller.
- **Kapsamlı tampon kopya geçersizleştirme (`VICTORY_COPY_SCOPED=1`, `foxhound` PR #552 / `mandy`):** Oyun bir tampona yazdığında tüm önden yenilenen kopyaları sıfırlamak yerine sadece gerçekten dokunduğu adres aralığını (ve eşlenik sayfalarını) yeniler.
- **Aynı veriyi tekrar yazmayı atlama (`VICTORY_LAND_SAME`, varsayılan açık; `=0` kapalı, `foxhound` PR #552 / `mandy`):** Ekran kartından dönen veri zaten oyun belleğinde aynıysa tekrar yazmaz ve gereksiz 600 karelik shader-yazma işareti koymaz.

### Launcher (`VIRiptide.exe`)
- **`Antigravity ayarları` profili güncellendi:** 6 çekirdek CPU dengeleyici, 3 DirectStorage işçisi, `2048 MB` streaming havuzu, `%50` dünya LOD ve düşük trafik/yaya yoğunluğuna ek olarak artık **`VICTORY_BVH_STUB=1`** ve **`VICTORY_COPY_SCOPED=1`** otomatik açık gelir.

## v4.5 · Antigravity CPU/RAM & Yoğunluk · 3 Aralık 2026

### Katman (`victory.exe`)
- **6 çekirdek CPU eşit dağılımı (`VICTORY_CPU_AFFINITY`):** `SetThreadGroupAffinity` ve `SetThreadAffinityMask` (`api-ms-win-core-processtopology-*`) çağrıları HLE katmanında yakalanır. `<= 8` mantıksal işlemcide (örn. Ryzen 5 3500X `6c/6t`) varsayılan `balance` modu Xbox'ın 7 çekirdek / 14 thread (`0x3FFF`) kilitlerini tüm çekirdeklere açar ve `SetThreadIdealProcessorEx` ile 0..5 çekirdeklerine dengeli dağıtır. `> 8` çekirdekte varsayılan `remap` modu aralık dışı bitleri güvenli katlar (`VICTORY_CPU_AFFINITY=stock|remap|balance`).
- **DirectStorage işçi dengesi:** `<= 8` mantıksal işlemcide varsayılan decompression işçi sayısı `(logical / 2).max(2)` (6c/6t için `6 → 3`) olarak dengelendi; hem CPU rekabeti hem geçici RAM kullanımı azalır (`VICTORY_DSTORAGE_WORKERS` ile değiştirilebilir).
- **Gerçek trafik ve yaya yoğunluğu yamaları (`VICTORY_VEHICLE_DENSITY`, `VICTORY_PED_DENSITY`):** `CVehiclePopulation` (`+0x0b94800`, `+0x095c709`) ve `CPedPopulation` (`+0x06dd58a0`, `+0x3b68cd0`, `+0x00e9f40`) için bayt-doğrulanmış canlı çarpan yamaları (`none`/`min`/`low`/`med`/`high` veya `0.0..1.0`).

### Launcher (`VIRiptide.exe`)
- **Yeni hazır profil: `Antigravity ayarları`:** 6 çekirdek CPU + 16 GB RAM için tek tıkla optimizasyon (Series S, `2048 MB` streaming havuzu, `%50` dünya LOD, `%25` araç/yaya yoğunluğu, `VICTORY_CPU_AFFINITY=balance`, `VICTORY_DSTORAGE_WORKERS=3`).
- **Yeni arayüz ayarları (Basit ve Gelişmiş mod):** Araç yoğunluğu, Yaya yoğunluğu, Streaming bellek havuzu (RAM) ve Dünya LOD mesafesi (CPU) — hiçbiri shader önbelleğini yeniden derletmez.

## v4.4 · Riptide · 2 Aralık 2026

### Depo
- **Depo adı artık `notrexa/Riptide`.** Launcher'ın ana sayfası güncellemeleri buradan çekiyor; README'lerdeki `git clone` satırı yeni adda.

### Katman
- **Kompakt performans monitörü (F4):** Sol üstte büyük FPS, kare süresi, renkli CPU ve GPU yük çubukları, VRAM ve RAM. Launcher'daki "FPS ve performans göstergesi" anahtarıyla açılır, oyunda F4 ile açılıp kapanır; normal (teşhis olmayan) derlemede de çalışır. Eski ayrıntılı panel `VICTORY_PANEL=full` ile.
- **Daha fazla FPS için deneysel kısma:** ağaç ve gölge çizimlerini atlama, `VICTORY_MIP_BIAS` (dokular daha erken düşük çözünürlüğe iner), `VICTORY_WORLD_DIST_SCALE` alt sınırı 0.20'den 0.10'a. Oyunda henüz denenmedi.

### Launcher
- **Yeni görünüm (VILauncher renkleri):** nötr siyah ve gri zemin, düz pembe OYNA düğmesi, 10 px yumuşak köşeler. Sayfa değişince içerik kayarak beliriyor; yan menü satırları, üst menü, anahtarlar ve OYNA üzerine gelince yumuşakça aydınlanıyor.
- **Profil arama kutusu** yan menünün üstünde.
- **Oyun kapanınca launcher'ı yeniden aç:** "Oyun açılınca launcher'ı kapat" açıkken, oyun bitince launcher kendiliğinden geri gelir; oyun çöktüyse hata kodunu gösterir.
- **Yeni ayarlar:** gölgeleri kapat, yansımaları kapat, uzak trafiği azalt.
- Üst menüde etkin olmayan sekmeler artık gri görünüyor (hepsi beyazdı).

## v4.3 · VI Riptide · 2 Aralık 2026

### Yeni ad: VI Riptide
- Proje artık **VI Riptide**. Launcher penceresi, F1 oyun menüsü, belgeler ve görseller yeni adı taşıyor; launcher exe'si `VIRiptide.exe`.
- **Yeni logo:** altın → turuncu → pembe → mor "VI", içinde palmiye, altında camgöbeği dalga, yanında pembe "Riptide". Yan menünün başında ve ana sayfada.
- **Yeni ana sayfa görseli:** gün batımında plaj, palmiyeler ve sahil şeridi. F1 menüsünün üst şeridinde de aynı görsel ve logo.
- Eski banner ve logolar depodan kaldırıldı; görseller `docs/vi-riptide/` altında.

### Depo
- **README İngilizce ve Türkçe:** [README.md](README.md) · [README.tr.md](README.tr.md), en üstte dil seçimi.
- **Güncellemeler iki dilde:** İngilizce [CHANGELOG.md](CHANGELOG.md), Türkçe bu dosya.

## v4.2 · VI Riptide · 2 Aralık 2026

### Launcher (`launcher-3060` · yeni tasarım, GTA VI renkleri)
- **Yeni düzen (VILauncher tarzı):** Solda koyu yan menü (logo, profil listesi ya da ayar bölümleri, görünüm ve dil), sağ üstte **ANA SAYFA · AYARLAR · GÜNLÜK** sekmeleri. Alt çubuk kalktı; OYNA ana sayfada, diğer sayfalarda üst satırda.
- **Ana sayfa:** Tam ekran gün batımı plaj görseli, saydam logo, gün batımı geçişli OYNA düğmesi, yanında ⋮ menüsü (shader derle, pipeline ısıt, önbellek klasörü, günlük). Altında konsol, büyütücü, kare üretimi ve ekran kartı özeti.
- **GTA VI renk şeması:** Derin alacakaranlık moru zemin, VI logosunun altın → turuncu → pembe → mor geçişi. Seçili sekme gün batımı çizgisiyle, seçili ayar bölümü pembe çubukla gösterilir.
- **Ayar sayfaları:** Kutusuz gruplar, "başlık + açıklama solda, kontrol sağda" satırları, sade düğmeler ve anahtarlar. Yeni uygulama ikonu.
- **Sağlamlık:** Ayar ve profil dosyaları önce geçici dosyaya yazılıp yerine taşınıyor (yarıda kalan yazma dosyayı bozmuyor). Pencere başlığı tek sabitte (F1 menüsü onu arıyor).
- **Daha önce eklenip depoya girmemiş olanlar:** Oyun açılınca launcher'ı kapatma (oyun ayrık başlatılır, çıktısı kayda yazılır), FPS göstergesi anahtarı (`VICTORY_PANEL`, F4), ağaç/bitki atlama (`VICTORY_NO_TREES`).

## v4.1 · VI Riptide · 2 December 2026

### Launcher (`launcher-3060` · Simple Mode & Multi-Language UI)
- **Simple Mode (enabled by default):** Reduced visual clutter on startup with 3 focused tabs (**Home**, **Graphics**, **Controls**), a compact 1-click profile selector on Home, a 3-button **View Distance / Quality preset** (*Stock / Balanced / High FPS*) in Graphics, and hidden low-level `VICTORY_*` details/secondary cache buttons. Switch between **Simple** and **Advanced** anytime from the sidebar.
- **11-Language Interface & Auto-Detection (`i18n.rs`):** Automatically detects the Windows UI language via `GetUserDefaultUILanguage()` (`Auto`) and supports manual switching between **Türkçe, English, Español, Português, Deutsch, Français, Italiano, Polski, Русский, 简体中文, and 日本語**, including automatic Windows CJK font fallback loading for Chinese and Japanese.
- **Full Localization & Shortcuts:** Translated the sidebar, Home, Graphics, Controls, Profiles, Tools/Log headers, bottom action bar, and the `F1` in-game overlay menu, and surfaced `F1` + `F3` Driving WASD hints cleanly.

## v4.0 · VI Riptide · 2 Aralık 2026

### Katman (`foxhound` + Leila + Hydra yamaları)
- **Çökme ve kararlılık:** `draw.rs` içindeki `quiet_budget` `clamp(min > max)` paniği giderildi; 16 GB RAM'de ani doku sıçramasına yol açan `VICTORY_TEXTURE_CATCHUP=1` Hız paketinden çıkarıldı.
- **16 Leila yaması (GPL-3.0):** Eşli `wave64` öykünmesi (`0008`), açık su 16×16 düzeltmesi + VRAM bütçe kapısı (`0004`, `VICTORY_WATER_TILE_SLOTS` önbellek anahtarıyla), 16 GB RAM sıkışınca sayfaları Windows'a geri verme (`0012`), statik örnekleyicili pipeline kütüphanesi (`0006`), bekleyen doku slotlarının nötr gri okunması (`0022`), toplu tazeleme/15 sn tarama/küçük kopyalarda beklemesiz devam/AVX2/kelime kelime yazma izleme (`0007`, `0010`, `0026–0030`) ve zemin/ayna/NaN görüntü düzeltmeleri (`0021`, `0023–0025`).
- **Bellek sınıfına göre geri kopyalama (`VICTORY_UNIFIED_BACK`):** Oyunun CPU'dan okumadığı GPU yazıları RAM'e geri kopyalanmaz (geri kopyalama 21,2 MB → 0,6 MB/kare).
- **`watch.rs` kilit hızlandırması:** Tek geçişli `ask_once`, atomik `KEPT` hızlı yolu ve $O(\log N)$ `ahead_contains` ikili araması (50/50 birim testi geçti).
- **Hydra bayt kontrollü RAGE 9 LOD / motor kalitesi (`ToLIManl/VIctory-Hydra`, GPL-3.0):** `victory-loader` içine `VICTORY_LOD_SCALE`, `VICTORY_SMALL_CULL`, `VICTORY_VEHICLE_LOD_BIAS`, `VICTORY_LOW_SHADOWS`, gölge/ağaç/sis/akış havuzu yamaları eklendi (9/9 test).
- **`F3` Araba WASD modu (`gameinput.rs`):** Oyun içinde `F3` ile `W`=gaz, `S`=fren/geri, `Space`=el freni modu açılıp kapatılır.

### Launcher ve Profil
- `VIctory-NVIDIA` seçenekleri ve ölü değişkenler temizlendi (eski ayarlar otomatik olarak `foxhound` katmanına geçer).
- **Grafik** sayfasına Hydra LOD/gölge/sis kontrolleri ve başlatmada `MFGUnlocker.dll` + `winhttp.dll` çakışma uyarısı eklendi.
- GTA PC tuş haritası, Türkçe karaktersiz `Streamline` yolu, `Borderless` + 2X FG + küçük doku paketleri (`32 MB`, `6 ms`) profili ayarlandı; `low_volumetric` beyaz kare bloklara yol açtığı için kapalı bırakıldı.
- Ayrıntılı özet ve ölçümler: [GELISME-BELGESI.md](GELISME-BELGESI.md).

## v3.0 · VI Riptide · 30 Kasım 2026

İlk derlenmiş sürüm: **Releases** sayfasında hazır launcher exe'si ve `victory.exe` (katman) var. Aşağıda v2'den bu yana gelen her şeyin özeti.

### Bu sürümde yeni
- **F1 oyun menüsü yeniden düzenlendi:**
  - Ekrana göre büyüyor (en fazla 1180x900); sığmazsa kayıyor.
  - Üstünde VI Riptide banner'ı var.
  - Sağdaki "Görüntü" kartı genişledi; mod ve kat seçenekleri artık taşmıyor, alttaki düğmeler kesilmiyor.
  - Seçenek düğmelerinin yazıları ("Performans" gibi) artık iki satıra bölünmüyor.
- **OptiScaler / DLSS Enabler yalnızca oyuna:** `version.dll` olarak dururken launcher'ın içine de yükleniyordu; F1 menüsü açılınca launcher'ı kapatıyordu. Artık `winhttp.dll` adıyla duruyor: DLSS Enabler'ın kabul ettiği bir ad (psapi, version, winhttp, winmm, dbghelp, dxgi), launcher'ın hiç yüklemediği ve oyunun açılışta kendisinin yüklediği bir ad. Katman onu ayrıca kendisi de yüklüyor (`VICTORY_PRELOAD_DLLS`); önce OptiScaler, sonra MFG Unlocker. (`OptiScaler.dll` adıyla DLSS Enabler "Proxy has an incompatible file name" diyip açılmıyordu.)

### v2'den bu yana (özet)
- **Katman:** foxhound tabanı ve bizim 16 GB düzeltmelerimiz:
  - FSR kare üretimi (AMD FidelityFX).
  - VIctory-NVIDIA'dan gölgelendirici ve yüz düzeltmeleri.
  - Kart adım sınırı 65536.
  - Küçük gönderimleri birleştirme, CPU yığını.
  - Modları yalnızca oyuna yükleme.
- **Launcher:**
  - Yeni ad ve logo (VI Riptide), banner'lı üst şerit.
  - Ana sayfada GitHub güncellemeleri, Profiller sekmesi, katman seçimi (bizimki / VIctory-NVIDIA / ikisi bir arada).
  - FSR / DLSS modları ve kare üretimi seçimi; foxhound ayarları.
  - 4 GB kart profili.
  - F1 oyun menüsü.
  - Oyna oyunu hemen başlatıyor.
- **Çökme düzeltmeleri:**
  - Series S'te FSR yalnızca Kalite.
  - Oyunun donma koruması kapalı.
  - Bellek dolunca bekleme.
  - Eski teşhis derlemesi kullanılmıyor.

### İndirip kurmak
1. Releases'tan v3.0 zip'ini indir ve bir klasöre çıkar.
2. AMD FidelityFX ve Intel XeSS dosyaları zip'te hazır. MFG Unlocker ve OptiScaler `Modlar` klasöründe kapalı; açmak için `BENIOKU.txt`'ye bak.
3. Launcher exe'sini aç ve Ana sayfadan oyun klasörünü (kendi dökümün) seç.

## v2.4 · Yeni logo ve güncellemeler sayfası · 30 Kasım 2026

### Launcher
- **Yeni logo ve simge:** mor–pembe "VI", içinde palmiye, altında camgöbeği dalga. Exe, pencere ve görev çubuğu simgesi oldu.
- **Banner üst şeritte:** launcher'ın üstünde artık VI Riptide banner'ı var. Pencere genişledikçe şerit de büyüyor.
- **Ana sayfada güncellemeler:** Ana sayfanın en üstünde bir "Güncellemeler" paneli var. Bu depodaki en yeni sürüm notunu ve son değişiklikleri GitHub'dan çekip gösteriyor. Ayrıca "Yenile" düğmesi, "Tüm güncellemeler" ve "GitHub deposu" bağlantıları var. Windows'un kendi curl'üyle çalışıyor; hesap ya da kişisel veri gönderilmiyor.
- **Düzeltme:** sol menüdeki bilgi satırları artık son menü öğesinin üstüne binmiyor.

## v2.3 · VI Riptide · 30 Kasım 2026

Proje yeni adıyla: **VI Riptide** (eski adı VIctory Launcher 3060). Launcher penceresi, başlık ve oyun menüsü yeni adı taşıyor.

### Katman
- **Modlar yalnızca oyuna yükleniyor (`VICTORY_PRELOAD_DLLS`):** MFG Unlocker gibi `winmm.dll` / `version.dll` adlı modlar launcher'ın içine de yükleniyor ve onu çökertiyordu. Mod düz bir adla duruyor, katman onu oyunun içinde kendisi yüklüyor.
- **Küçük gönderimleri birleştirme (`VICTORY_UM_COALESCE_KB`, Neptune_VI U1):** karta giden, aralarında küçük boşluk olan kopyalar tek gönderimde gidiyor.
- **CPU yığını (`VICTORY_CARD_CPU_HEAP`, VIctory-NVIDIA #1823):** kart kopyalarının CPU tarafı sürücünün kilitli belleği yerine sayfalanabilir RAM'de duruyor.

### Launcher
- **Profiller sekmesi:** hazır profiller ve kendi kayıtların (yükle, üzerine kaydet, sil). `profiller.json`.
- **Katman seçimi:** bizim katman, VIctory-NVIDIA ya da ikisi bir arada (birleşik derleme).
- **Ortak bellek denemeleri** (Performans sayfası): Resizable BAR kart pencereleri, gönderim birleştirme, CPU yığını.
- **Performans paketi "Test D":** VIctory-NVIDIA perf-pack ölçümlerinden güvenli olanlar (oyun thread'leri normal önceliğe sınırlı, ses hariç; gönderen thread yükseltilmiş; sessiz beklemeler; aynı tabloları atlama; dar bariyerler; 6 çekirdeğe göre thread sayıları). Zararlı bulunanlar kapalı.
- **Takılma önleme:** katman ya da shader'ı etkileyen bir ayar değiştiyse Oyna, shader'ları oyundan önce bir kez çevirir; aksi halde oyun hemen açılır. Yeni katmanla oyun binlerce shader'ı oynarken çeviriyordu.
- **DLSS Performans etiketi:** 960x540 → 1920x1080.

### Notlar
- DLSS Enabler (OptiScaler) MFG Unlocker ile birlikteyse `OptiScaler.ini` içinde `EnableFsr3Inputs`, `UseFsr3Inputs`, `EnableFfxInputs`, `UseFfxInputs`, `EnableFsr2Inputs`, `UseFsr2Inputs` = `false` olmalı. Yoksa OptiScaler oyunun büyütme çağrılarını kapar, DLSS kare üretimi açılmaz ve üretilen kareler ekrana gelmez.

## v2.2 · 29 Kasım 2026

### Çökme ve hata düzeltmeleri
- **Series S'te FSR yalnızca Kalite:** oyunun FSR4'ü yalnızca 1280x720 sahneyi kabul ediyor; başka modda oyun kendini kapatıyordu. Launcher Series S'te her zaman Kalite gönderir, diğer modlar gri.
- **F1 menüsü launcher küçültülmüşken de açılıyor:** F1, oyunun çıktısını okuyan iş parçacığında yakalanıyor. Launcher simge durumundaysa Windows üzerinden açılıyor; menü kapanınca yeniden küçülüyor. Her F1 kayda da yazılıyor.
- **Eski teşhis derlemesi kullanılmıyor:** `victory-diag.exe`, `victory.exe`'den eskiyse launcher uyarır ve normal katmanı çalıştırır. Eski derlemede FSR ve F1 menüsü yoktu.

### Katman
- **Gölgelendirici düzeltmeleri** ([trustno1-coder/VIctory-NVIDIA](https://github.com/trustno1-coder/VIctory-NVIDIA)'dan):
  - `s_min` / `s_max` karşılaştırma bayrağını doğru ayarlıyor; arkalarındaki dallar artık yanlış tarafa gitmiyor.
  - Bir programın sabit tablosu komutlarının bittiği yerden başlıyor.
  - Yüz programları başlıktaki boyutun ötesindeki paylaşımlı belleği kullanabiliyor. Önceden bazı yüzlerin sadece göz ve dişleri çiziliyordu (`VICTORY_LDS_BOUNDS_EXEMPT`).
- **Kart adım sınırı 12288 → 65536:** yoğun şehirde (karede 10 binden fazla çizim) 18–24 ms'lik GPU takılmalarını kaldırır.
- **FSR kare üretimi:** arka tampon biçimi olarak ekran zincirinin kendi biçimi kullanılıyor; kendi durum satırı var.
- **DLSS kare üretimi:** gösterilen kat sayısı `VICTORY_FRAMEGEN_X` ile 2–6 arası seçilebiliyor (2'den fazlası RTX 50 ister).

### Launcher
- **Oyna oyunu hemen başlatır:** gölgelendirici çevirme ve pipeline ısıtma artık yalnızca kendi düğmeleriyle, elle çalışır.
- **Yeni profil:** "4 GB ekran kartı" (cool_fox'un 4 GB ayarları). Küçük kart tamponları, Port 1 ve 5 kapalı.
- **Grafik sayfasına yeni ayarlar, ikisi de varsayılan kapalı:**
  - **Yansıma tahmini:** araçları yeşil ya da mor gösterebiliyor.
  - **Su ışığı:** açık suda siyah bloklar bırakıyor ve karede ~15 ms yiyor.
- **DLSS kare üretimi kat sayısı seçimi.**

### Belgeler
- **[SISTEM.md](SISTEM.md):** sistemin nasıl çalıştığı; parçalar, akış, ayarlar, FSR, F1 menüsü, profiller, derleme ve sorun giderme.

## v2.1 · 28 Kasım 2026

### FSR / DLSS modları (Grafik sayfası, Yeni altyapı sayfası, F1 menüsü)
- **Büyütücü seçimi:**
  - **Oyunun kendi:** eskisi gibi.
  - **FSR:** oyunun kendi FidelityFX'i, seçilen modda (`VICTORY_FSR_PATH=1`).
  - **DLSS:** NVIDIA Streamline ile. Yalnızca Series X profilinde çalışır; Streamline klasörünü sen seçersin.
- **Mod:** Yerel (AA) %100, Kalite %67, Dengeli %59, Performans %50, Ultra performans %33 (`VICTORY_DLSS_MODE`). Seçilen modda sahnenin kaç piksel çizileceği de gösteriliyor; örneğin Series S Performans'ta 960x540 → 1920x1080.
- **Kare üretimi:**
  - **Kapalı.**
  - **FSR:** her kartta çalışır.
  - **DLSS:** RTX 40 ve sonrası, DLSS büyütücüyle birlikte.
  - Kare üretimi açılınca gönderim hattı kendiliğinden açılır.
- Uyumsuz seçimler uyarı veriyor: Series S'te DLSS, DLSS büyütücü olmadan DLSS kare üretimi, eksik AMD ya da Streamline dosyaları.
- Eski "FSR kare üretimi" anahtarı yeni seçime kendiliğinden taşınır.

### foxhound'un ayarları artık launcher'da
- **Pencere:** pencere, kenarlıksız ya da tam ekran (`VICTORY_DISPLAY`).
- **Kare hızı:** 30 (oyunun kendi), 40 ya da 60 (`VICTORY_FRAME_INTERVAL_MS`).
- **Series X yerel 1440p** (`VICTORY_NATIVE_1440P`).
- **Ekran kartı belleği sınırı** (`VICTORY_VRAM_BUDGET_MB`).
- **İşlem önceliği:** normal, normalin üstü ya da yüksek. Oyun açıkken anında değişir (F1 menüsünden de).
- **Teşhis derlemesi:** `victory-diag.exe` ile oynamak için.

## v2 · 28 Kasım 2026

### Katman
- **Taban değişti:** cool_fox yerine [foxhound](https://github.com/readmet3xt-lab/foxhound) 0.2.0-pre.4. Ondan gelenler:
  - Sahne geçişinde donmayı azaltan yumuşak görünümler (`VICTORY_SOFT_VIEWS=copies`).
  - Daha ucuz tanımlayıcı (descriptor) eşitlemesi.
  - Oyun açıkken yeniden okunan klavye/fare dosyası (`VICTORY_CONTROLS_FILE`).
  - Gölgelendirici çevirme ve pipeline ısıtma araçları.
- **v1 düzeltmelerimiz taşındı:**
  - Oyunun kendi donma koruması kapalı (açık kalsın istenirse `VICTORY_HANG_WATCHDOG=1`).
  - Bellek dolunca çökme yerine bekleyip yeniden deneme (`VICTORY_PRELUDE_RETRY_MS`).
  - Dokular küçük paketlerle yükleniyor; miktar RAM'e ve kart belleğine göre kendiliğinden azalıyor.
  - Menüdeyken hızlı doku yükleme.
  - Pencere başlığı `VICTORY_CAPTION` ile, geçici doku rengi `VICTORY_NEUTRAL` ile ayarlanıyor.
- **Yeni: FSR Kare Üretimi (deneysel)**, `crates/victory-gpu/src/streamline/fsr.rs`.
  - Ne yapar: AMD FidelityFX SDK 2.x ile iki gerçek karenin arasına bir kare üretir. NVIDIA dahil her D3D12 kartta çalışır.
  - Nasıl çalışır: oyunun ekran zinciri SDK'nın ara kare zinciri olur. Oyunun kendi FidelityFX büyütmesinin derinlik, hareket vektörü ve kamera bilgisi her karede SDK'ya verilir.
  - Açmak için: `VICTORY_FRAMEGEN=fsr`. DLL'ler `victory.exe`'nin yanındaki `fsr\` klasöründen (ya da `VICTORY_FSR_DIR`) yüklenir ve imzaları kontrol edilir.
  - Gerekenler: gönderim hattı (`VICTORY_ASYNC_SUBMIT=1` ya da `VICTORY_THIN=1`) ve oyunun FidelityFX yolu (Series S'te 1920x1080 FSR4).
  - Bilinen sınırlar: arayüz ayrı verilmiyor, ara karelerde kayabilir. Oyunda henüz ölçülmedi.

### Launcher (`launcher-3060/`)
- **Yeni tasarım:**
  - 80'ler Miami gecesi teması: gün batımı, çizgili güneş, palmiyeler, parlayan ızgara; Bahnschrift başlıklar.
  - Sayfalar: Ana sayfa, Grafik, Performans, Kontroller, Yeni altyapı, Araçlar ve günlük.
  - Eğik, renk geçişli OYNA düğmesi; parlayan anahtarlar.
- **Yeni altyapı sayfası:**
  - FSR kare üretimi anahtarı. AMD dosyaları yoksa uyarır.
  - foxhound modu ve bu katmanın getirdikleri.
- **Oyun içi menü (F1):**
  - Katman, oyun penceresindeki F1'i launcher'a bildirir (`VICTORY_LAUNCHER_KEYS=1`). Launcher da oyunun üstünde her zaman önde duran bir menü açar.
  - Anında uygulananlar: fareyle kamera, hassasiyet, Y eksenini ters çevirme.
  - Yeniden başlatınca uygulananlar: FSR kare üretimi, ortam ışığı. "Yeniden başlat" oyunu bu ayarlarla açar; "Oyundan çık" da var.
  - Görmek için: `VICTORY_LAUNCHER_MENU_PREVIEW=1` ile launcher menüyü hemen açar.
- **Oyna'ya basınca sırası:** gölgelendiriciler (yalnızca katman ya da ilgili bir ayar değiştiyse) → pipeline ısıtma → oyun.
- **Profiller:** "Bu PC için" (RTX 3060 / 3500X / 16 GB'ta test edilen ayarlar) ve "RTX 4060 / i5-13400F" (henüz denenmedi).
- **Yollar:** oyun ve önbellek klasörleri başka PC'de kendiliğinden bulunur.
- **Kayıtlar:** son çalıştırmanın kaydı `son-calistirma.log`, bir öncekinin kaydı `onceki-calistirma.log` dosyasına yazılır.

## v1 · 27 Kasım 2026
cool_fox tabanlı ilk sürüm (dal `main`). Bellek dolunca bekleme, küçük doku paketleri, menüde hızlı yükleme,
donma korumasının kapatılması, klavye + fare.
