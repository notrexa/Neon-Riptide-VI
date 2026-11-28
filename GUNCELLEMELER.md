# Güncellemeler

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
  - 80'ler Miami gecesi teması: gün batımı, çizgili güneş, palmiyeler, neon ızgara; Bahnschrift başlıklar.
  - Sayfalar: Ana sayfa, Grafik, Performans, Kontroller, Yeni altyapı, Araçlar ve günlük.
  - Eğik, renk geçişli OYNA düğmesi; neon anahtarlar.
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
