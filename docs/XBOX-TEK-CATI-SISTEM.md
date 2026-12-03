# Xbox Scarlett Tek Çatı Yönetim Sistemi — 6 Çekirdek CPU & 16 GB RAM Dağıtım Rehberi

Bu belge, `game_scarlett_master.exe` (`1.0.2.1`) ve `foxhound` (`victory.exe`) içindeki gerçek donanım, bellek, ayar ve iş parçacığı (*thread*) dağıtım mekanizmalarını özetler; **6 çekirdekli (Ryzen 5 3500X) + 16 GB RAM + 12 GB VRAM (RTX 3060)** sistemde yükü eşit dağıtmak için gereken değerleri verir.

---

## 1. Tek Çatı Donanım & Birleşik Bellek (`XGameRuntimeInitialize` + `XMemAlloc`)

- **GDK Başlatma:** Oyun açılışta `XGameRuntimeInitialize` ile Xbox GDK çalışma zamanını başlatır ve donanım profilini (Series S *Lockhart* / Series X *Anaconda*) belirler.
  - Not: `.rdata` `+0x678e228` fonksiyonun kendisi değil, bir hata metnidir (`"XGameRuntimeInitialize must be called be(fore)…"`). Fonksiyonun adresi doğrulanmadı.
- **Birleşik Bellek (UMA):** Xbox Series X|S'te CPU ve GPU tek bir fiziksel bellek havuzunu paylaşır; büyük tahsisler `XMemAlloc` üzerinden yapılır.
  - Not: `.rdata` `+0x6791a9d` `XMemAlloc` değil, `__XMemAllocationHooks__` adının geçtiği bir metin parçasıdır. `XMemAlloc`'un adresi doğrulanmadı.
- **PC'de bu birleşik bellek yoktur; katman onu taklit eder (asıl CPU yükü bu):**
  - Xbox'ta GPU, CPU'nun yazdığı veriyi kopyalamadan okur. PC'de ekran kartının ayrı belleği vardır; `victory.exe` oyunun belleğindeki dokuları ve tamponları izleyip her karede kartın belleğine taşır.
  - Ölçüm (`son-calistirma.log`, 2 Aralık, ufka bakarken 6-8 FPS): kare başına **200-250 MB doku yenileme (30-45 ms)** ve **20-35 ms tampon kopyası**. Hepsi katmanın tek gönderim iş parçacığında, çizim başına yaklaşık 10 µs. GPU bu sırada %72-75 dolu ve 25-36 ms boş bekliyor.
  - Doku yenilemesinin büyük kısmı `VICTORY_TEXTURE_GUARD=0` (launcher'da "doku koruması" kapalı) yüzündendir: koruma kapalıyken görünür her doku her karede baştan sona okunup hash'lenir.
- **PC'de Neden 13.5 / 15.9 GB RAM Doluyor?**
  - Series S varsayılanıyla oyun **`3977 MiB`** fiziksel streaming havuzu (`+0x24796d3`) ayırır; buna katmanın kopyaları (kartta ~1.8 GB host kopyası, 4 GB doku bütçesi), D3D12 kaynakları, `DirectStorage` (`dstorage.rs`) tamponları ve Windows/shader önbelleği eklenince `16 GB` sistem RAM'i sınıra dayanır.

---

## 2. Tek Çatı Ayar & Kalite Merkezi (`CSettingsManager` @ `+0xaad3ce0`)

- **Merkezi Singleton:** `CSettingsManager::sm_Instance` (`+0xaad3ce0`, vtable `0x6194cc0`).
- **Ayar Yuvaları:** `CSettingsManager::Create` içinde (`+0x2240ee0` civarı; burası fonksiyon başı değil) `0x2490` baytlık yönetici nesnesi ayrılır; içinde `0x6F8` baytlık `CSettings` yapıları (`+0x848`, `+0xF40`...) bulunur.
- **Aktif Ayar:** `vtable+0x48` (`+0x5073a10`) yuvalar arasında seçim yapmaz, her zaman `+0x848`'deki **ilk** `CSettings`'i döndürür (`lea rax, [rcx+0x848]; ret`).
- **`CSettingsManager::ApplySettings` (`+0x22434a0`):**
  - `lodScale` (`+0xa15e200`), `smallCullThreshold` (`+0x684984c`), `vehicleLodBias` (`+0x8fe0850`), gölge atlası (`+0x1ce8bb0`), hacimsel sis (`+0x1c9bea0`), ağaç/foliage (`+0x5eb78d0`) ve RT/BVH havuzunu (`+0x56f6cc0`) tek merkezden günceller.
  - `vtable+0xD8` (`+0x19c5fc0`) üzerinden kayıtlı **30 alt sisteme** (`OnSettingsChanged` callback'leri) tek seferde bildirir. *(Bu madde doğrulanmadı.)*

---

## 3. 6 Çekirdekli İşlemciye (6c/6t) Yükü Eşit Pay Etme

Xbox Series X|S'te 7 oyun çekirdeği vardır; 6 çekirdekli (`6c/6t`) işlemcide iş parçacıkları sıkışırsa `CPU %100` darboğazı oluşur. Ölçülen asıl darboğaz ise katmanın **tek gönderim iş parçacığıdır** (bkz. bölüm 1): bu iş tek bir iş parçacığında yürür, iş parçacığı ayarlarıyla bölünemez; ancak çizim sayısını ve doku yenilemesini azaltmak yardımcı olur. `foxhound` içindeki ilgili anahtarlar:

1. **`VICTORY_FAST_CORES` — bu işlemcide etkisi yok:**
   - [`cores.rs`](file:///c:/Users/ELC1/Desktop/GTA%20VI%20XBOX%20Series%20S%20Data/Yeni%20klas%C3%B6r%20(2)/foxhound/crates/victory-gpu/src/cores.rs) (`victory-gpu`; varsayılan `2`) kare bekleyen iş parçacıklarını **yalnızca iki çekirdek sınıfı olan** işlemcilerde (ör. Intel P/E çekirdekleri) hızlı çekirdeklere yönlendirir.
   - Bütün çekirdekler aynı sınıftaysa hızlı çekirdek listesi boş döner ve hiçbir iş parçacığı sabitlenmez. Ryzen 5 3500X'in 6 çekirdeği aynı olduğundan `0`, `1` ya da `2` aynı sonucu verir.
2. **`VICTORY_MAP_THREADS=1`:**
   - [`xmem.rs`](file:///c:/Users/ELC1/Desktop/GTA%20VI%20XBOX%20Series%20S%20Data/Yeni%20klas%C3%B6r%20(2)/foxhound/crates/victory-hle/src/modules/xmem.rs) içinde sayfa eşleme (*page mapping*) işini tek iş parçacığında tutar; 6 çekirdekte ekstra bağlam değiştirme (*context switch*) ve kilit çekişmesini önler. (Ayar verilmezse varsayılan `8` iş parçacığıdır; `auto` yüke göre seçer.)
3. **`VICTORY_PIPELINE_WORKERS=2` (veya `3`):**
   - [`make.rs`](file:///c:/Users/ELC1/Desktop/GTA%20VI%20XBOX%20Series%20S%20Data/Yeni%20klas%C3%B6r%20(2)/foxhound/crates/victory-gpu/src/pipeline/make.rs) içinde shader/pipeline derleme işçilerini 6 çekirdeğin tamamını boğmayacak şekilde sınırlar (`2` veya `3` işçi, kalan 3-4 çekirdek oyun ana/render iş parçacıklarına kalır).
4. **CPU Draw-Call Yükünü Azaltma (`engine.rs`):**
   - `VICTORY_WORLD_DIST_SCALE=0.50` (uzak bina/obje LOD alanını %25'e düşürür)
   - `VICTORY_SMALL_CULL=3.5` (uzaktaki küçük objeleri/telleri erken eler)
   - `VICTORY_VEHICLE_DENSITY=low` + `VICTORY_PED_DENSITY=low` (veya `none`)
   - `VICTORY_SHADOW_CASCADES=1` + `VICTORY_SHADOW_DIST=0`

---

## 4. 16 GB RAM ve 12 GB VRAM Arasında Eşit Bellek Paylaşımı

1. **`VICTORY_STREAM_POOL_MB=2048` (`engine.rs` @ `+0x24796d3`):**
   - Series S'in `3977 MiB` fiziksel streaming havuzunu `2048 MiB`'a indirerek sistem RAM'inde **~1.9 GB** boşluk açar.
2. **`VICTORY_VRAM_BUDGET_MB=9216` (veya `8192`, [`host.rs`](file:///c:/Users/ELC1/Desktop/GTA%20VI%20XBOX%20Series%20S%20Data/Yeni%20klas%C3%B6r%20(2)/foxhound/crates/victory-gpu/src/host.rs)):**
   - RTX 3060 `12 GB` VRAM'in taşmasını ve Windows'un sistem RAM'ine (*Shared GPU Memory*) taşma yapmasını engeller.
3. **Merkezi Nesne Havuzları (`GetPoolSize` @ `+0x50cef40`):**
   - `Vehicles` (`0x74b31be3`) ve `Peds` (`0x8da12117`) gibi motor havuzları boyutlarını buradan alır (hash ile tablo araması; bulunamazsa varsayılan boyut).
   - Yoğunluk çarpanları (`VICTORY_VEHICLE_DENSITY`, `VICTORY_PED_DENSITY`) havuz boyutunu değiştirmez, yalnızca kaç araç/yaya üretileceğini azaltır. Bu yüzden asıl kazanç CPU'dadır (daha az nesne, daha az çizim). Havuz belleği büyük olasılıkla önceden ayrıldığı için RAM kazancı sınırlıdır (doğrulanmadı).
4. **`VICTORY_TEXTURE_GUARD` (launcher'da "doku koruması"):**
   - Açıkken bir doku yalnızca oyun ona yazdığında yeniden okunur (her doku yine 8 karede bir kontrol edilir; kaçırılan değişiklik bulunursa 64 kare boyunca her karede kontrol edilir). Kapalıyken her görünür doku her karede okunur: kare başına ~230 MB ve 35-50 ms.
   - Deride/telefonda renk gürültüsü nedeniyle kapatılmıştı; bu gürültünün olası nedeni olan "kartın boyadığı dokunun üzerine eski veri yazılması" artık `UPLOAD_GUARD` (varsayılan açık) ile engelleniyor. Açıp oyunda denemek gerekiyor.

---

## 7. `game_scarlett_master.exe` (`1.0.2.1`) Çekirdek & Bellek Tersine Mühendislik Bulguları (3 Aralık 2026)

### A. CPU Çekirdek Zamanlayıcısı (IAT & `.text` Çağrı Noktaları)
| API | DLL | IAT RVA | Oyun İçi Çağrı Noktaları (`.text`) | Görevi |
|---|---|---|---|---|
| `SetThreadGroupAffinity` | `api-ms-win-core-processtopology-l1-1-0.dll` | `0x6793B88` | `0x1AD10EF`, `0x19AFCEA` | Tüm RAGE thread'lerinin Xbox 7-çekirdek maskelerini (`0x01..0x40`) atar |
| `GetThreadGroupAffinity` | `api-ms-win-core-processtopology-l1-1-0.dll` | `0x6793B80` | `0x1AD10D4`, `0x19AFCD4` | Mevcut grup affinity yapısını okur |
| `GetLogicalProcessorInformation` | `api-ms-win-core-sysinfo-l1-1-0.dll` | `0x6793BB0` | `0x1F676A0`, `0x1F676E9` | `popcnt` ile fiziksel ve mantıksal çekirdek sayısını hesaplar |
| `CreateThread` | `api-ms-win-core-processthreads-l1-1-0.dll` | `0x67934A0` | `0x1AD1070`, `0x1AD107B`, `0x55E88D0` | `CREATE_SUSPENDED` ile thread açıp öncelik + affinity atar |

### B. 6 Çekirdekli İşlemcide (`6c/6t`, Maske `0x3F`) Eşit Dağılım Çözümü (`VICTORY_CPU_AFFINITY`)
- `0x577FA99` noktasında oyunun **`mov edx, 0x3FFF`** (Xbox Scarlett'in 14 SMT iş parçacığı = 7 çekirdek × 2 thread) maskesini doğrudan `SetThreadGroupAffinity`'ye geçirdiği tespit edildi. 6c/6t (`0x3F`) bir işlemcide `process_mask` dışındaki bitler Windows'ta `ERROR_INVALID_PARAMETER (87)` ile sessizce reddedilir.
- `victory-hle/src/modules/kernel.rs` içine `SetThreadGroupAffinity` ve `SetThreadAffinityMask` HLE yakalayıcısı eklendi.
- `<= 8` mantıksal işlemcide otomatik `balance` modu:
  - Oyunun tek çekirdeğe kilitlediği veya `0x3FFF` gibi aralık dışı maskelerini süreç maskesine (`0x3F` = 6 çekirdek) açar.
  - `SetThreadIdealProcessorEx` ile her thread'e `asked_bit % 6` (veya çok çekirdekli havuzlarda round-robin `counter % 6`) ideal çekirdek atayarak 6 çekirdeğe eşit dağılım ve L2 önbellek yerelliği sağlar.
  - `victory-hle/src/modules/dstorage.rs` içinde `<= 8` çekirdekte varsayılan DirectStorage decompression işçi sayısı `6 → 3` olarak dengelendi (CPU çekişmesini ve geçici RAM tamponlarını azaltır).

### C. RAGE 9 Ana Bellek Havuzu Tablosu (`0x2479690` — Series S vs Series X)
`0x2479690` fonksiyonu (`IsXboxSeriesS()` sonrası `cmovne` dizisi) oyunun tüm ana bellek bütçelerini tek yerden kurar:

| Global RVA | Xbox Series S (`Lockhart`) | Xbox Series X (`Anaconda`) | Rolü |
|---|---:|---:|---|
| `0x9C3E060` | **3.977 MiB** (`0xF8900000`) | **6.236 MiB** (`0x185C00000`) | Ana fiziksel streaming havuzu (`VICTORY_STREAM_POOL_MB` ile yamalanır) |
| `0x98D26E0` | **1.029 MiB** (`0x40500000`) | **1.855 MiB** (`0x73F00000`) | Ana oyun/kaynak sanal yığını (Game Virtual Heap) |
| `0x98D26E8` | **96 MiB** (`0x06000000`) | **246 MiB** (`0x0F600000`) | İkincil kaynak havuzu |
| `0x98D26F0` | **100 MiB** (`0x06400000`) | **200 MiB** (`0x0C800000`) | Alt sistem / fizik-ses çalışma havuzu |
| `0x98D2700` | **100 MiB** (`0x06400000`) | **100 MiB** (`0x06400000`) | Sabit çalışma havuzu |
| `0x98D26F8` | **80 MiB** (`0x05000000`) | **80 MiB** (`0x05000000`) | Sabit alt havuz |
| `0x98D2708` / `0x98D2718` | **16 + 16 MiB** | **64 + 64 MiB** | İki küçük tampon havuzu |
| `0x98D2710` / `0x98D2720` | **8 + 1 MiB** | **8 + 1 MiB** | Çekirdek meta tamponları |
| **Toplam RAGE Havuzları** | **5.423 MiB (~5,30 GiB)** | **8.854 MiB (~8,65 GiB)** | + D3D12/Vulkan kopyaları ve Windows = 16 GB PC'de RAM tavanı |

### D. Birleşik Bellek (RAM) Sorguları
| API | IAT RVA | Oyun İçi Çağrı Noktaları | Not |
|---|---|---|---|
| `GlobalMemoryStatusEx` | `0x6793BD0` | `0x55FDEB3` | `victory-hle/xmem.rs` tarafından yakalanır (`VICTORY_TITLE_AVAIL_MB`) |
| `XMemGetWorkingSetStatistics` | `0x6793A30` (thunk `0x5F3FCF0`) | `0x2216008`, `0x2216042`, `0x247454E` | Açılışta serbest working set kontrolü (`>= 100 MiB`) |
| `D3D12ConfigureVirtualMemoryX` | `0x6793C08` (thunk `0x5F3FD60`) | `0x1E1CFE0` | Sanal bellek sayfa tablosu kurulumu |
| Series S Fiziksel Streaming Havuzu | — | `0x24796D3` (`engine.rs`) | Stok `3977 MiB`; `VIRiptide.exe` üzerinden `VICTORY_STREAM_POOL_MB=2048` ile ~1.9 GB RAM tasarrufu |
