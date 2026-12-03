# Trafik ve yaya yoğunluğu araştırması (Tamamlandı — 2 Aralık 2026)

Hedef: `game_scarlett_master.exe` 1.0.2.1 içinde gerçek araç ve yaya yoğunluğu çarpanlarını bulup [`engine.rs`](file:///c:/Users/ELC1/Desktop/GTA%20VI%20XBOX%20Series%20S%20Data/Yeni%20klas%C3%B6r%20(2)/foxhound/crates/victory-loader/src/engine.rs) içinde bayt-doğrulanmış `VICTORY_VEHICLE_DENSITY` ve `VICTORY_PED_DENSITY` anahtarlarını eklemek.

## 1. Neden `0x43f0fd02` (`CSettings`) kullanılmadı?

- `0x43f0fd02` (`pedDensity` `+0x10`, `vehicleDensity` `+0x14`, vtable `+0x6554fe8`, ctor `+0x5812b10`) `CGraphicsSettings + 0x270` (`CSettings + 0x6c0`, `CSettingsManager + 0xf08`) içinde yer alıyor (`CSettingsManager::sm_Instance` = `+0xaad3ce0`).
- Tüm 248 `CSettingsManager` çapraz referansı, tüm `OnSettingsChanged` geri çağrıları, `ApplySettings` (`+0x22434a0`) ve tüm `+0x6d0` / `+0x6d4` tam sayı okumaları tarandı: Xbox Scarlett sürümünde hiçbir nüfus/trafik kodu bu iki alanı okumuyor (ölü/PC şema kalıntısı).

## 2. Doğrulanan gerçek RAGE 9 nüfus çarpanları (`1.0.2.1`)

### Araç yoğunluğu (`CVehiclePopulation` — `Vehicles` havuz hash `0x74b31be3` @ `+0x00bf99d`)
- **Rastgele trafik çarpanı (`GetRandomVehicleDensityMultiplier` @ `+0x513f300`, 5 çağıran dahil `+0x0d57372` ve `+0x5572593`):**
  - Çarpan globali: `[+0x0a4a7d28]`
  - Her karede `1.0f` olarak sıfırlanan yer: **`+0x0b94800`** (`mov dword ptr [+0x0a4a7d28], 1.0f; ret`, 11 bayt)
- **Park edilmiş araç çarpanı (`GetParkedVehicleDensityMultiplier` @ `+0x4f566a0`, 2 çağıran dahil `+0x4ea2d7b`):**
  - Çarpan globali: `[+0x0a4a7d20]`
  - Her karede `1.0f` olarak sıfırlanan yer (`ResetPerFrameMultipliers` @ `+0x095c700`): **`+0x095c709`** (`mov dword ptr [+0x0a4a7d20], 1.0f`, 10 bayt)
  - Script native (`+0x095c760`) `vminss` kullandığı için görev/ara sahne `0.0f` sınırları korunur.

### Yaya yoğunluğu (`CPedPopulation` — `Peds` havuz hash `0x8da12117` @ `+0x003afc9`)
- **Ortam yaya yoğunluğu (`GetPedDensityMultiplier` @ `+0x4ea85a0` -> `+0x4ea8430`):**
  - `xmm0`'ı `[+0x06dd58a0]` ile çarpar (`+0x4ea85dd`), ardından kare-başına script çarpanı `[+0x06dd5888]` (`SET_PED_DENSITY_MULTIPLIER_THIS_FRAME` @ `+0x4bdf080 -> +0x3b6d500`) ile birleştirir.
  - `.data` başlangıç değeri: **`+0x06dd58a0`** (`1.0f`, 4 bayt)
  - `.text` içindeki tek yazıcı (`+0x3b68bf3` -> **`+0x3b68cd0`**): `vbroadcastss` + `vmovlps` ile `+0x06dd58a0` ve `+0x06dd58a4`'e `1.0f` yazar; `mov dword ptr [+0x06dd58a0], scale` + `mov dword ptr [+0x06dd58a4], 1.0f` + `ret` (21 bayt) ile yama yapıldı.
- **Senaryo / kalabalık ikincil yaya çarpanı (`+0x00e9f40` via `+0x00e9f30` -> `+0x3b70bb6`):**
  - `[+0x06dd5884] * [+0x06dd5878]` döndüren 17 baytlık fonksiyona (+8 bayt `CC` hizalama boşluğu içinde) `vmulss xmm0, xmm0, [+0x06dd58a0]; ret` (toplam 25 bayt) eklendi.

## 3. Kullanım (`victory.exe`)

Her iki ortam değişkeni varsayılan olarak kapalıdır (stock = %100):

- `VICTORY_VEHICLE_DENSITY`: `none`/`zero`/`0.0` (`%0`), `min` (`%10`), `low` (`%25`), `med` (`%50`), `high` (`%75`) veya `0.0..1.0` arası ondalık (`stock`/`off`/`0`/`1`/`1.0` = stok).
- `VICTORY_PED_DENSITY`: aynı değerler (`none`/`min`/`low`/`med`/`high` veya `0.0..1.0`).
- F1 durum çıktıları: `VICTORY_ENGINE_STATUS_VEHICLE_DENSITY` ve `VICTORY_ENGINE_STATUS_PED_DENSITY` (`Done` / `Differs` / `Failed`).

## 4. Doğrulama

- `cargo test --release -p victory-loader` (`VICTORY_TITLE_EXE=game_scarlett_master.exe` ile): `53` birim + `3` entegrasyon testi geçti (`golden_title_exe_bytes_if_present` ve canlı x64 `density_sites_geometry_and_live_x64_exec` dahil).
- `victory.exe` `play` profili (`-C target-cpu=x86-64-v3`) ile derlendi ve [`victory.exe`](file:///c:/Users/ELC1/Desktop/GTA%20VI%20XBOX%20Series%20S%20Data/Yeni%20klas%C3%B6r%20(2)/Launcher%20Claude%20Project/victory.exe) (`10,915,328` bayt) olarak güncellendi.
- **Sıradaki adım:** Ev sahnesi gibi CPU sınırlı bir bölgede `VICTORY_VEHICLE_DENSITY=low` ve `VICTORY_PED_DENSITY=low` (veya `none`) ile oyun içi FPS ölçümü yapmak.
