# VIctory Launcher 3060: Sistem

Bu belge sistemin **nasıl çalıştığını** anlatır: parçalar, aralarındaki akış, ayarların katmana nasıl gittiği, FSR, F1 menüsü, profiller, derleme ve sorun giderme.
Yapılanların ve yapılacakların günlüğü ayrıdır: [PROJE-DURUMU.md](PROJE-DURUMU.md).

> Amaç: Xbox Series S/X dökümünü (sürüm 1.0.2.1, TitleId `7952987A`) düşük sistemde akıcı oynatmak.
> Ana hedef: RTX 3060 12 GB, Ryzen 5 3500X (6 çekirdek / 6 iş parçacığı), 16 GB RAM, Windows 11.
> Depoda oyun dosyası yoktur; herkes kendi yasal kopyasıyla kullanır.

---

## 1. Genel bakış

```
 ┌────────────────────────┐   ortam değişkenleri (VICTORY_*)   ┌──────────────────────────┐
 │ VIctory-Launcher.exe   │ ─────────────────────────────────▶ │ victory.exe (katman)     │
 │ (Rust + egui)          │   victory.exe run <oyun> ...        │ foxhound + bizim yamalar │
 │  - ayarlar, profiller  │ ◀───────────────────────────────── │  - HLE (Xbox sistem      │
 │  - Oyna sırası         │   stdout / stderr satırları         │    çağrıları)            │
 │  - F1 oyun menüsü      │   ("victory-key F1" dahil)          │  - D3D12 çevirisi        │
 │  - kayıt dosyası       │                                     │  - GFX10 → DXIL          │
 └───────────┬────────────┘                                     └────────────┬─────────────┘
             │ controls.txt (fare / hassasiyet / Y ters, canlı)               │
             └────────────────────────────────────────────────────────────▶ │
                                                                             ▼
                                                             game_scarlett_master.exe
                                                             (kendi dökümün, Game\)
```

- **Launcher:** ayarları tutar, ortam değişkenlerine çevirir, katmanı başlatır, çıktısını okur ve kaydeder, F1 menüsünü gösterir.
- **Katman (`victory.exe`):** Xbox oyununu Windows'ta doğrudan çalıştırır. Konsolun sistem çağrılarını taklit eder (HLE), grafik komutlarını D3D12'ye, AMD GFX10 gölgelendiricilerini DXIL'e çevirir.
- **Oyun:** değiştirilmez. Katman onu belleğe yükleyip gerekli yerleri yamalar.

---

## 2. Klasörler

Hepsi `GTA VI XBOX Series S Data\` altında:

| Klasör | İçerik |
|---|---|
| `Game\` | Oyunun dökümü (`game_scarlett_master.exe` ve dosyaları). Dokunulmaz. |
| `Launcher Claude Project\` | Oynamak için kurulu dosyalar (aşağıda). |
| `Launcher Claude Project\victory-launcher\` | Launcher'ın kaynak kodu. |
| `foxhound\` | Katmanın kaynak kodu. Dal `vl3060`. |
| `gh-v2\` | GitHub'daki `v2` dalının yerel kopyası. |
| `cool_fox\` | Eski (v1) katmanın kaynak kodu. |
| `Neptune_VI\`, `Neptune-Oyun\` | Başka bir çatal; karşılaştırma için. |
| `VIctory-NVIDIA\` | Düzeltme kaynağı olarak indirilen çatal. |

**`Launcher Claude Project\` içi:**

| Dosya | Ne |
|---|---|
| `VIctory-Launcher.exe` | Launcher. |
| `victory.exe` | Katman (foxhound + bizim yamalar + FSR kare üretimi + VIctory-NVIDIA gölgelendirici düzeltmeleri). |
| `victory-diag.exe` | Aynı katmanın teşhis derlemesi (yavaş, ayrıntılı kayıt). |
| `fsr\` | AMD FidelityFX DLL'leri (FSR kare üretimi için) ve AMD lisansı. |
| `victory-launcher.json` | Launcher ayarları. |
| `son-calistirma.log`, `onceki-calistirma.log` | Son iki çalıştırmanın tam kaydı. |
| `hazirlik.txt` | Gölgelendiricilerin hangi katman ve ayarlarla çevrildiği (damga). |
| `victory-onceki-*.exe`, `victory-coolfox.exe`, `victory-diag-coolfox.exe` | Eski katmanlar, yedek. |
| `PROJE-DURUMU.md`, `SISTEM.md` | Belgeler. |
| `tasarim\` | Launcher ekran görüntüleri. |

**Kullanıcı klasöründe (`%LOCALAPPDATA%\VIctory\`):**

| Yer | Ne |
|---|---|
| `cache-pareto\` | Çevrilmiş gölgelendiriciler ve pipeline önbelleği. |
| `controls.txt` | Klavye ve fare ayarları. Katman yarım saniyede bir okur. |
| `data\7952987A\` | Oyunun kayıtları, `crashes.log` ve `temp\*.crash.log`. |

---

## 3. Oyna'ya basınca ne olur

1. Launcher, eksik var mı diye bakar: `victory.exe` ve `game_scarlett_master.exe` yerinde mi.
2. **Oyun hemen başlar:** `victory.exe run <oyun exe> --console series-s|series-x --execute`. Gölgelendiriciler oyun istedikçe çevrilir; ilk karşılaşılan yerlerde kısa takılmalar olabilir.
3. Çıktı launcher'ın "Araçlar ve günlük" sayfasına ve `son-calistirma.log`'a yazılır. Bir önceki kayıt `onceki-calistirma.log` olur.

**Önceden hazırlamak istersen** (alt çubuktaki düğmeler, elle):
- **Shader'ları derle:** `victory.exe shaders <oyun klasörü>`. Oyunun bütün gölgelendiricilerini bu kart için önceden çevirir. Uzun sürer. Bitince hangi katman ve ayarlarla çevrildiği `hazirlik.txt`'ye yazılır.
- **Pipeline'ları ısıt:** `victory.exe warm`. Önceki oyunlarda kaydedilen pipeline'ları sürücü önbelleğine hazırlar.

Bu iki araca `VICTORY_HOST_WAVE=32` da verilir: NVIDIA kartlar 32 şeritli dalga kullanır.

---

## 4. Launcher

### 4.1 Sayfalar

| Sayfa | İçerik |
|---|---|
| Ana sayfa | Profiller, oyun klasörü, konsol (Series S / X), katman yolu, donanım bilgisi. |
| Grafik | Büyütücü ve kare üretimi (FSR / DLSS), pencere modu, kare hızı, çözünürlük, iç ölçek, ışık, yansıma tahmini, su ışığı. |
| Performans | İşlem önceliği, iş parçacıkları, doku yükleme, bellek, çizim yamaları (portlar). |
| Kontroller | Fareyle kamera, hassasiyet, Y ters, F1 menüsü bilgisi. |
| Yeni altyapı | FSR / DLSS özeti, foxhound modu ve getirdikleri. |
| Araçlar ve günlük | Teşhis derlemesi, çeviri işçileri, günlük seviyesi, önbellek yolu, ek ortam değişkenleri, canlı kayıt. |

### 4.2 Profiller

Bir profile tıklamak ilgili ayarları bir kerede yazar. Sonra bir ayarı elle değiştirirsen profil "Özel"e geçer.

| Profil | Ne için | Öne çıkanlar |
|---|---|---|
| **Bu PC için** | RTX 3060 / 3500X / 16 GB (test edildi) | Series S, 1280x720 çıkış, iç ölçek 0.75 (960x540), kare başına 128 MB doku, normal öncelik, az iş parçacığı. |
| **RTX 4060 / i5-13400F** | 8 GB kart, 32 GB RAM | Series S, FSR4 ile 1080p, Port 1 kapalı. Denenmedi. |
| **4 GB ekran kartı** | 4 GB kartlar (cool_fox'un 4 GB ayarları) | Series S, 1280x720 ve 0.67, kart tamponları 256 MB, Port 1 ve 5 kapalı, kare başına 64 MB doku. Denenmedi. |
| **Orijinal (pareto)** | Hiçbir şeyi değiştirmeden | Eski cool_fox başlatıcısının değerleri. |
| **Özel** | Kendi ayarların | — |

### 4.3 Ayarlar ortam değişkenine nasıl gider

`Settings::env()` her ayarı bir `VICTORY_*` değişkenine çevirir. Sıra:

1. Sabit temel set (pareto).
2. Launcher ayarları: işlemci, doku, port, çözünürlük, ışık.
3. **foxhound modu açıksa:**
   - foxhound'un sabit seti (`FOXHOUND_FIXED`): yumuşak görünümler, eşitleme ayarları vb.
   - `VICTORY_CONTROLS_FILE` ve `VICTORY_LAUNCHER_KEYS=1`.
   - Büyütücü, kare üretimi, pencere, VRAM sınırı, kare hızı, yansıma, su ışığı.
4. **Ek ortam değişkenleri** (Araçlar sayfası) en son uygulanır ve her şeyi ezer.

Launcher çalışırken her başlatmada bütün liste kayda yazılır; hangi ayarla oynandığı oradan görülür.

### 4.4 Önemli kurallar

- **Series S'te FSR yolu yalnızca "Kalite".** Oyunun FSR4 tabloları sadece 1920x1080 çıkış ve 1280x720 sahne kabul ediyor. Başka boyutta oyun kendini kapatıyor. Launcher Series S'te hangi mod seçilirse seçilsin oyuna Kalite gönderir, diğer modları gri gösterir.
- **FSR modu ya da FSR kare üretimi açıksa** Series S'te çıkış 1920x1080'e sabitlenir; özel çözünürlük ve iç ölçek kullanılmaz.
- **Özel çözünürlük (Series S):** oyunun FSR4'ü yerine kendi büyütücüsüne geçilir (`VICTORY_UPSCALER=6`). Bu PC'de en hızlı yol bu.
- **Teşhis derlemesi** yalnızca `victory.exe`'den eski değilse kullanılır. Eskiyse launcher uyarır ve normal katmanı çalıştırır.
- Ayar dosyasını elle değiştireceksen önce launcher'ı kapat; kapanırken dosyayı yeniden yazar. Dosya BOM'suz UTF-8 olmalı.

---

## 5. Katman (foxhound tabanlı)

Kaynak: [readmet3xt-lab/foxhound](https://github.com/readmet3xt-lab/foxhound) 0.2.0-pre.4 (GPL-3.0). Dal `vl3060` üzerine eklenenler:

| Commit | Ne |
|---|---|
| `b54ab09` | Bizim v1 düzeltmeleri: oyunun donma korumasının kapatılması, bellek dolunca bekleme, uyarlanabilir doku yükleme, menüde hızlı yükleme, pencere başlığı, `VICTORY_NEUTRAL`. |
| `8e673a1` | FSR Kare Üretimi (`VICTORY_FRAMEGEN=fsr`). |
| `df3b1ca` | VIctory-NVIDIA'dan gölgelendirici düzeltmeleri: karşılaştırma bayrağı, sabit tablo, yüz programlarının paylaşımlı belleği. |

foxhound'dan gelen başlıcalar: sahne geçişinde donmayı azaltan yumuşak görünümler (`VICTORY_SOFT_VIEWS`), daha ucuz tanımlayıcı eşitlemesi, oyun açıkken okunan kontrol dosyası, DLSS (Streamline) desteği, gölgelendirici çevirme ve ısıtma araçları.

### 5.1 Oyunun donma koruması

Oyun, ana döngüsü 30 saniye ilerlemezse kendini kapatır (bellekte sıfır adrese yazar). Bu PC'de yüklemeler bu kadar uzun sürebildiği için bu koruma katmanda kapatılıyor (`hang_watchdog.rs`). Açmak için `VICTORY_HANG_WATCHDOG=1`.

### 5.2 Bellek

- Oyunun bir anda yüzlerce MB doku istediği anlarda bellek yetmezse katman çökmek yerine bekleyip yeniden dener (`VICTORY_PRELUDE_RETRY_MS`).
- Kare başına yüklenen doku miktarı RAM ve kart belleği doluluğuna göre kendiliğinden küçülür.
- Menüdeyken (kare başına az çizim) dokular daha hızlı yüklenir.

---

## 6. FSR ve DLSS

### 6.1 Büyütücü

| Seçim | Ne yapar | Ortam değişkeni |
|---|---|---|
| Oyunun kendi | Series S: FSR4 (2/3 ölçek) ya da özel çözünürlükte kendi büyütücüsü. | — |
| FSR | Oyunun kendi FidelityFX yolu, seçilen modda. | `VICTORY_FSR_PATH=1`, `VICTORY_DLSS_MODE=<mod>` |
| DLSS | NVIDIA DLSS (Streamline). Yalnızca Series X. Streamline klasörünü kendin indirirsin. | `VICTORY_DLSS=1`, `VICTORY_DLSS_MODE`, `VICTORY_STREAMLINE_DIR` |

Modlar: Yerel (AA) %100, Kalite %67, Dengeli %59, Performans %50, Ultra performans %33. Series S'te yalnızca Kalite (bkz. 4.4).

### 6.2 FSR Kare Üretimi (`VICTORY_FRAMEGEN=fsr`)

Kod: `foxhound\crates\victory-gpu\src\streamline\fsr.rs`.

1. Açılışta `victory.exe`'nin yanındaki `fsr\` klasöründen (ya da `VICTORY_FSR_DIR`) `amd_fidelityfx_loader_dx12.dll` yüklenir ve AMD imzası kontrol edilir.
2. Oyunun ekran zinciri (swap chain), SDK'nın **ara kare zinciri** olarak oluşturulur.
3. Oyun her karede kendi FidelityFX büyütmesini çağırır. Katman bu çağrıdan derinlik, hareket vektörleri ve kamera bilgisini not eder.
4. Her gösterimden önce kare üretimi yapılandırılır ve hazırlık geçişi aynı kuyruğa gönderilir. SDK iki gerçek karenin arasına bir kare üretir.

Gerekenler:
- Gönderim hattı açık olmalı: `VICTORY_ASYNC_SUBMIT=1` ya da `VICTORY_THIN=1`. Launcher bunu kendisi açar.
- Oyunun FidelityFX yolu çalışmalı; Series S'te 1080p FSR4.

Sınırlar:
- Arayüz ayrı verilmiyor, ara karelerde biraz kayabilir.
- Tepki süresi gerçek FPS'te kalır; yalnızca görüntü akıcılaşır.
- Bu PC'de henüz ölçülmedi.

### 6.3 DLSS Kare Üretimi

RTX 40 ve sonrası, DLSS büyütücüyle birlikte (`VICTORY_FRAMEGEN=1`). RTX 3060'ta yok.

---

## 7. Oyun içi menü (F1)

1. Launcher oyunu `VICTORY_LAUNCHER_KEYS=1` ile başlatır.
2. Oyun penceresinde F1'e basılınca katman çıktısına `victory-key F1` satırını yazar ve launcher'ın öne gelmesine izin verir.
3. Launcher bu satırı **oyunun çıktısını okuyan iş parçacığında** yakalar. Launcher simge durumundaysa onu Windows üzerinden açar; küçültülmüş bir pencere ne ekranını yeniler ne de açtığı pencereleri gösterir.
4. Menü, ekranın ortasında her zaman önde duran ayrı bir pencere olarak açılır.
5. F1, Esc ya da "Oyuna dön" menüyü kapatır. Launcher önceden simge durumundaysa yine küçülür, oyun önde kalır.

| Menüde | Ne zaman uygulanır |
|---|---|
| Fareyle kamera, hassasiyet, Y ters | **Anında** (`controls.txt`, oyun yarım saniyede bir okur). |
| İşlem önceliği | **Anında** (Windows `SetPriorityClass`). |
| Büyütücü, mod, kare üretimi, ortam ışığı | **Yeniden başlatınca.** "Yeniden başlat" oyunu kapatıp bu ayarlarla açar. |
| Oyundan çık | Oyunu kapatır. |

Önizleme (oyun olmadan):
- `VICTORY_LAUNCHER_MENU_PREVIEW=1`: menü hemen açılır.
- `VICTORY_LAUNCHER_MENU_PREVIEW=<saniye>`: o kadar saniye sonra, oyunun gönderdiği F1 satırının aynısı gönderilir.

---

## 8. Kontroller

- Klavye sanal gamepad gibi çalışır.
- Fareyle kamera açıkken fare sağ çubuk olur, sol ve sağ tık LT/RT. İmleç pencerede tutulur; Alt'a basılıyken serbest kalır.
- Ayarlar `%LOCALAPPDATA%\VIctory\controls.txt` dosyasına yazılır:
  ```
  mouse 1
  sensitivity 1.00
  invert_y 0
  ```

---

## 9. Görüntü düzeltmeleri

| Ayar | Varsayılan | Neden |
|---|---|---|
| Yansıma tahmini (`VICTORY_AMBIENT_SPECULAR`) | Kapalı | Açıkken araçlar yeşil ya da mor çıkabiliyor. |
| Su ışığı | Kapalı | Açıkken açık suda siyah bloklar oluşuyor ve karede ~15 ms gidiyor. Kapalıyken iki su ışığı programı `VICTORY_LEAVE_OUT` ile atlanır; su biraz daha koyu ve mavi. |
| Sabit ortam ışığı | Açık (Bu PC için) | Işın izleme yok; tahmini ışık parlak kapılarda görüntüyü beyazlatıyordu. |

---

## 10. Derleme

Gerekenler: Windows 10/11 x64, Rust (`rust-toolchain.toml`), Visual Studio Build Tools (C++ masaüstü).

```powershell
# Katman
cd "GTA VI XBOX Series S Data\foxhound"
cargo build --release --locked -p victory --target-dir target/dist
# Teşhis derlemesi
cargo build --profile diag --locked -p victory --features diagnostics --target-dir target/dist

# Launcher
cd "..\Launcher Claude Project\victory-launcher"
cargo build --release
cargo test --release
```

Kurulum: `target\dist\release\victory.exe` → `Launcher Claude Project\victory.exe`, `target\dist\diag\victory.exe` → `victory-diag.exe`, `victory-launcher\target\release\victory-launcher.exe` → `VIctory-Launcher.exe`. Oyun açıkken `victory.exe` üzerine yazılamaz; adı değiştirilebilir.

Bilinen: `victory-shader`'ın 3 testi (dikdörtgen ve barycentric donanım testleri) bu PC'de DXIL doğrulayıcısı yüzünden değişiklik olmadan da başarısız.

---

## 11. Sorun giderme

| Belirti | Nereye bak | Olası sebep |
|---|---|---|
| Oyun birkaç dakika sonra kapanıyor | `%LOCALAPPDATA%\VIctory\data\7952987A\crashes.log` | "maxRenderSize must be 1280x720": Series S'te Kalite dışı FSR modu. Çökme adresi `+0x2215c35` ise oyunun donma koruması (o exe'de kapalı değil). |
| "host GPU failure … 0x8007000E" | `son-calistirma.log` | Bellek yetmedi. Doku yükleme miktarını düşür, tarayıcıyı kapat. |
| F1 menüsü gelmiyor | Kayıtta "F1: oyun menüsü açılıyor" satırı | Satır yoksa F1 oyundan gelmemiştir: foxhound modu açık mı, oyun penceresi odakta mı? |
| FSR kare üretimi çalışmıyor | Kayıtta "FSR Frame Generation stays off: …" | `fsr\` klasörü eksik, gönderim hattı kapalı ya da teşhis derlemesi eski. |
| Yükleme ekranında masaüstü donuyor | — | "Kartı sürekli uyanık tut" açık olabilir; kapalı tut. |
| Araçlar yeşil / mor | — | Yansıma tahmini açık. |

Hata bildirirken iki dosya gerekir: `Launcher Claude Project\son-calistirma.log` ve `%LOCALAPPDATA%\VIctory\data\7952987A\crashes.log`.

---

## 12. Lisanslar ve kaynaklar

- Katman: GPL-3.0-or-later. [Marvisak/VIctory](https://github.com/Marvisak/VIctory) → [DoubleGhosty/cool_fox](https://github.com/DoubleGhosty/cool_fox) (v1) ve [readmet3xt-lab/foxhound](https://github.com/readmet3xt-lab/foxhound) (v2); düzeltmeler [trustno1-coder/VIctory-NVIDIA](https://github.com/trustno1-coder/VIctory-NVIDIA)'dan.
- AMD FidelityFX DLL'leri AMD'nin lisansıyla dağıtılır (`fsr\AMD-FidelityFX-LICENSE.md`); depoda yoktur.
- NVIDIA Streamline (DLSS) kullanıcı tarafından indirilir; lisansı dağıtıma izin vermez.
- Bizim depo: [notrexa/VIctory-Launcher-3060](https://github.com/notrexa/VIctory-Launcher-3060) (herkese açık, dal `v2`).
