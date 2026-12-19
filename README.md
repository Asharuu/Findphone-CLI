<div align="center">

# Findphone-CLI

### Terminal-based Bluetooth Low Energy (BLE) device survey and RSSI signal hunter for Windows 10/11.

**Single 850.5 KB standalone Rust executable · Native Windows WinRT BLE · Zero runtime dependencies**

[![Platform](https://img.shields.io/badge/Platform-Windows%2010%2F11-0078D6?style=flat-square)](src/scanner.rs)
[![Rust](https://img.shields.io/badge/Rust-2024%20Edition-DEA584?style=flat-square)](Cargo.toml)
[![Binary Size](https://img.shields.io/badge/Binary-850.5%20KB-0EA5E9?style=flat-square)](Cargo.toml)
[![License](https://img.shields.io/badge/License-MIT-22C55E?style=flat-square)](Cargo.toml)

**[English](#english) · [Bahasa Indonesia](#bahasa-indonesia)**

<code>.\findphone.exe</code>

</div>

---

<a id="english"></a>
## English

**[Features](#en-features) · [Tutorial](#en-tutorial) · [CLI Options](#en-options) · [Architecture](#en-architecture) · [FAQ](#en-faq)**

<a id="en-features"></a>
### Features

| Category | Technical Details |
| :--- | :--- |
| **Live BLE Survey (Default)** | Scans nearby BLE advertisements via Windows WinRT (`btleplug`) and renders an in-place table sorted descending by RSSI (top 15 devices, 250 ms refresh). |
| **Targeted Hunt Mode** | Matches a target by advertised device name (case-insensitive substring), MAC address (case-insensitive exact), or Service UUID (128-bit, 32-bit, or 16-bit short form such as `ffff`). |
| **EMA RSSI Smoothing** | Filters shot-to-shot RF jitter using an Exponential Moving Average (`alpha = 0.35`) paired with an 8-sample sliding history window (last 6 samples shown as a trend). |
| **5-Tier Distance Classification** | Maps smoothed RSSI into proximity tiers: `>= -45 dBm` (*arm's reach*), `-60 dBm` (*same table*), `-72 dBm` (*same room*), `-85 dBm` (*far, or behind cover*), and `< -85 dBm` (*very far, or shielded*). |
| **Stale Signal Detection** | Marks the lock as `[!] NO SIGNAL / STALE` if no matching packets arrive within `--stale-timeout` seconds (default `3.5 s`). |
| **Proximity Audio (`--sound`)** | Non-blocking background thread using Win32 `Beep`: click cadence accelerates from `850 Hz` (`1.20 s` interval) at `-95 dBm` to `1400 Hz` (`0.12 s`) near `-50 dBm`, switching to a `1750 Hz` continuous chime at `>= -50 dBm` and muting within `50 ms` on stale signal. |
| **Local Device Cache (`--list`)** | Persists discovered devices atomically to `~/.findphone_cache.json` (`%USERPROFILE%\.findphone_cache.json`), preserving resolved names and unioning advertised Service UUIDs. |
| **Privacy Redaction (`--redact`)** | Masks MAC addresses (`AA:BB:**:**:**:FF`, `11-22-**-**-**-66`), long WinRT identifiers (`Blueto...CDEF`), and device names (`P***l`, `[Unknown/Masked]`) in survey mode for screenshots or recordings. |

<a id="en-tutorial"></a>
### Tutorial & Usage

#### 1. Installation

**Requirements:** Windows 10 or Windows 11 with a Bluetooth 4.0+ LE adapter enabled in Windows Settings.

- **Option A — Run the Prebuilt Binary (Fastest):**
  Use the compiled `findphone.exe` directly from the project root — no Python, runtime, or DLL installation required.
  ```powershell
  .\findphone.exe --help
  ```
- **Option B — Build from Source (Rust 2024 / Cargo):**
  ```powershell
  cargo test
  cargo build --release
  Copy-Item .\target\release\findphone.exe .\findphone.exe -Force
  ```

#### 2. Basic Scenario — Survey Nearby BLE Devices

1. Turn on Bluetooth in Windows Settings.
2. Start a live survey scan:
   ```powershell
   .\findphone.exe
   ```
3. Wait for nearby BLE advertisements to appear, sorted from strongest to weakest RSSI.
4. Note the target phone's advertised **Device Name**, **Address / MAC**, or **Service UUID**.
5. Press `Ctrl+C` to stop scanning and restore the terminal screen.

To inspect devices seen in earlier scans without turning on active scanning:
```powershell
.\findphone.exe --list
```

#### 3. Hunt Scenario — Locating a Phone Beacon

Because Android rotates its BLE MAC address periodically for privacy, hunting works most reliably against a fixed **Service UUID** or advertised **Device Name** emitted by a companion BLE beacon app.

1. Hunt by advertised device name:
   ```powershell
   .\findphone.exe Pixel_8
   ```
2. Hunt by 128-bit or 16-bit Service UUID with proximity audio feedback:
   ```powershell
   .\findphone.exe -u 0000ffff-0000-1000-8000-00805f9b34fb --sound
   # or short 16-bit UUID:
   .\findphone.exe ffff --sound
   ```
3. Walk slowly and watch the smoothed RSSI value and `Recent Trend` line rather than single instantaneous readings.
4. For screen recordings or demos in survey mode, enable privacy masking:
   ```powershell
   .\findphone.exe --survey --redact
   ```

#### 4. Known Limitations & Troubleshooting

- **No Remote Ringing:** Passive BLE scanning measures RF signal strength only; it cannot trigger sound on the phone.
- **Distance Only (No Bearing):** A single laptop Bluetooth radio cannot determine compass direction. Walk a few steps in one direction and check whether the smoothed RSSI trend rises or drops.
- **Indoor Attenuation:** Effective indoor range is roughly 10–20 meters in open space and drops significantly through walls, furniture, bags, pockets, or bodies.
- **Bluetooth Off / Missing Adapter:** If `findphone.exe` prints `Bluetooth Error`, verify Bluetooth is switched **ON** in Windows Settings and that the adapter supports BLE central mode.
- **Emergency Stop:** Press `Ctrl+C` at any time. The live alternate screen, cursor visibility, audio thread, and BLE watcher shut down cleanly.

<a id="en-options"></a>
### CLI Options & Controls

| Option / Control | Scope | Action |
| :--- | :--- | :--- |
| `[TARGET]` | Positional | Target Service UUID, Device Name, or MAC address to hunt. Runs survey mode when omitted. |
| `-s`, `--survey` | Flag | Force survey mode to list all nearby BLE devices (default when no target is provided). |
| `-l`, `--list` | Flag | Display previously discovered devices from `~/.findphone_cache.json` without scanning. |
| `--sound` | Hunt Mode | Enable Win32 `Beep` proximity cadence feedback. |
| `--redact` | Survey Mode | Mask MAC addresses and device names in the survey table. |
| `-u`, `--uuid <UUID>` | Hunt Mode | Specify target Service UUID explicitly (reference default UUID: `0000ffff-0000-1000-8000-00805f9b34fb`). |
| `--stale-timeout <SECS>` | Hunt Mode | Seconds without matching packets before marking signal stale (default: `3.5`). |
| `-v`, `--version` | Global | Print `findphone 0.1.0` and exit. |
| `-h`, `--help` | Global | Print usage, options, limitations, and examples. |
| `Ctrl+C` | In-App | Stop scanning, mute audio thread, restore terminal screen and cursor. |

<a id="en-architecture"></a>
### Architecture & Performance

Findphone-CLI is written in **Rust 2024 Edition** as a single statically linked binary (`870,912 bytes` / `850.5 KB`) compiled with `opt-level = "z"`, `lto = true`, `codegen-units = 1`, `strip = true`, and `panic = "abort"`.

- **Async BLE Ingestion ([src/scanner.rs](src/scanner.rs)):** Subscribes to `btleplug` WinRT `CentralEvent::DeviceDiscovered` and `DeviceUpdated` events on a `tokio` runtime. Cache persistence is offloaded via `tokio::task::spawn_blocking` so disk I/O never stalls the BLE event loop.
- **Signal Processing ([src/hunt.rs](src/hunt.rs), [src/models.rs](src/models.rs)):** `RssiSmoother` computes an EMA (`alpha = 0.35`) over incoming integer dBm packets alongside an 8-element `VecDeque`. `HuntTracker` evaluates target matching, tier classification, and wall-clock stale timeouts.
- **Flicker-Free TUI ([src/display.rs](src/display.rs)):** `LiveScreen` manages `crossterm` alternate screen entry, hidden cursor, line-by-line redraws, and RAII cleanup on `Drop`. On Windows startup, `SetConsoleOutputCP(65001)` enables clean UTF-8 box-drawing and signal bars (`█` / `░`).
- **Dedicated Audio Worker ([src/sound.rs](src/sound.rs)):** Runs Win32 `Beep` on a separate OS thread reading an `Arc<Mutex<SignalSnapshot>>` and `AtomicBool`, sleeping in `50 ms` slices so muting reacts immediately when a signal goes stale or `Ctrl+C` is pressed.
- **Atomic Cache ([src/cache.rs](src/cache.rs)):** Writes pretty-printed JSON to a sibling `.tmp` file before replacing `~/.findphone_cache.json`, maintaining schema compatibility with prior versions.

```text
src/
├── main.rs      # Tokio entrypoint
├── lib.rs       # Public library module exports (used by integration tests)
├── cli.rs       # Clap argument parsing, Windows UTF-8 setup, survey/hunt orchestration
├── scanner.rs   # btleplug WinRT BLE watcher and callback dispatcher
├── hunt.rs      # RssiSmoother (EMA + sliding window) and HuntTracker
├── models.rs    # DistanceTier thresholds, DiscoveredDevice, CachedDevice, HuntState
├── display.rs   # crossterm LiveScreen, survey table, hunt panel, cache table renderers
├── sound.rs     # Win32 Beep proximity worker thread and cadence math
└── utils.rs     # MAC/name redaction, UUID normalization, RSSI bar formatter
tests/           # 17 integration tests (cache, cli, hunt, integration, redact, smoothing)
```

<a id="en-faq"></a>
### FAQ

- **Why is there no `.venv` or Python dependency anymore?**
  The project was rewritten from Python (`bleak` + `rich`) to standalone Rust 2024 (`btleplug` + `crossterm`), reducing the workspace footprint from `32.55 MB` (mostly `.venv`) down to an `850.5 KB` native executable with identical CLI behavior and cache format.
- **Does it require Administrator privileges?**
  No. Passive BLE scanning through Windows WinRT works under a standard Windows user account as long as Bluetooth is enabled in Windows Settings.
- **Does Findphone-CLI send any Bluetooth data over the internet?**
  No. All scanning, RSSI smoothing, and device caching happen locally on your machine. The only file written is `~/.findphone_cache.json`.
- **Why does Windows Defender or SmartScreen sometimes warn on unsigned binaries?**
  Locally built Rust `.exe` binaries are unsigned. If you prefer verifying the binary yourself, run `cargo test` and `cargo build --release` directly from this repository.
- **Why can't I find my phone by its Bluetooth MAC address?**
  Modern Android and iOS devices randomize their BLE MAC address periodically for privacy. Use a companion BLE beacon app advertising a consistent Service UUID or local device name.

---

<a id="bahasa-indonesia"></a>
## Bahasa Indonesia

**[Fitur Utama](#id-fitur) · [Tutorial](#id-tutorial) · [Opsi CLI](#id-opsi) · [Arsitektur](#id-arsitektur) · [FAQ](#id-faq)**

<a id="id-fitur"></a>
### Fitur Utama

| Kategori | Detail Teknis |
| :--- | :--- |
| **Mode Survei BLE (Default)** | Memindai iklan (*advertisement*) BLE di sekitar lewat Windows WinRT (`btleplug`) dan menampilkan tabel live yang diurutkan dari RSSI terkuat (15 perangkat teratas, refresh 250 ms). |
| **Mode Hunt (Pelacakan Target)** | Mencocokkan target berdasarkan nama perangkat (*substring* tidak peka huruf besar/kecil), alamat MAC (cocok persis), atau Service UUID (128-bit, 32-bit, maupun bentuk pendek 16-bit seperti `ffff`). |
| **Smoothing RSSI EMA** | Meredam fluktuasi sinyal RF antar paket menggunakan *Exponential Moving Average* (`alpha = 0.35`) disertai *sliding window* 8 sampel (6 sampel terakhir ditampilkan sebagai tren). |
| **Klasifikasi 5 Tingkat Jarak** | Memetakan RSSI halus ke tingkat kedekatan: `>= -45 dBm` (*arm's reach*), `-60 dBm` (*same table*), `-72 dBm` (*same room*), `-85 dBm` (*far, or behind cover*), dan `< -85 dBm` (*very far, or shielded*). |
| **Deteksi Sinyal Stale** | Menandai status menjadi `[!] NO SIGNAL / STALE` apabila tidak ada paket yang cocok dalam rentang `--stale-timeout` detik (default `3.5 detik`). |
| **Umpan Balik Audio (`--sound`)** | Thread latar belakang non-blocking memakai Win32 `Beep`: ritme klik mempercepat dari `850 Hz` (jeda `1.20 dtk`) di `-95 dBm` hingga `1400 Hz` (`0.12 dtk`) mendekati `-50 dBm`, lalu berubah ke bunyi kontinu `1750 Hz` pada `>= -50 dBm` dan langsung senyap dalam `50 ms` saat sinyal hilang. |
| **Cache Perangkat Lokal (`--list`)** | Menyimpan perangkat yang pernah terdeteksi secara atomik ke `~/.findphone_cache.json` (`%USERPROFILE%\.findphone_cache.json`), mempertahankan nama yang pernah teridentifikasi dan menggabungkan daftar Service UUID. |
| **Redaksi Privasi (`--redact`)** | Menyamarkan alamat MAC (`AA:BB:**:**:**:FF`, `11-22-**-**-**-66`), ID WinRT panjang (`Blueto...CDEF`), dan nama perangkat (`P***l`, `[Unknown/Masked]`) di mode survei untuk keperluan tangkapan layar atau rekaman. |

<a id="id-tutorial"></a>
### Tutorial & Penggunaan

#### 1. Instalasi

**Kebutuhan:** Windows 10 atau Windows 11 dengan adaptor Bluetooth 4.0+ LE dalam keadaan aktif di Windows Settings.

- **Opsi A — Jalankan Binary Siap Pakai (Tercepat):**
  Jalankan `findphone.exe` langsung dari folder proyek tanpa perlu Python, `.venv`, atau runtime tambahan.
  ```powershell
  .\findphone.exe --help
  ```
- **Opsi B — Build dari Source (Rust 2024 / Cargo):**
  ```powershell
  cargo test
  cargo build --release
  Copy-Item .\target\release\findphone.exe .\findphone.exe -Force
  ```

#### 2. Skenario Dasar — Survei Perangkat BLE Sekitar

1. Aktifkan Bluetooth melalui Windows Settings.
2. Jalankan mode survei langsung:
   ```powershell
   .\findphone.exe
   ```
3. Amati daftar perangkat BLE yang muncul terurut dari sinyal RSSI terkuat ke terlemah.
4. Catat **Device Name**, **Address / MAC**, atau **Service UUID** ponsel target.
5. Tekan `Ctrl+C` untuk menghentikan pemindaian dan mengembalikan layar terminal.

Untuk melihat daftar perangkat dari pemindaian sebelumnya tanpa menyalakan pemindaian aktif:
```powershell
.\findphone.exe --list
```

#### 3. Skenario Hunt — Melacak Beacon Ponsel

Karena Android secara berkala merotasi alamat MAC BLE demi privasi, pelacakan paling andal dilakukan memakai **Service UUID** tetap atau **Device Name** dari aplikasi beacon BLE pendamping di ponsel.

1. Lacak berdasarkan nama perangkat:
   ```powershell
   .\findphone.exe Pixel_8
   ```
2. Lacak berdasarkan Service UUID 128-bit atau 16-bit disertai audio proximity:
   ```powershell
   .\findphone.exe -u 0000ffff-0000-1000-8000-00805f9b34fb --sound
   # atau UUID pendek 16-bit:
   .\findphone.exe ffff --sound
   ```
3. Berjalan perlahan dan perhatikan nilai RSSI halus serta baris `Recent Trend`, bukan satu pembacaan sesaat.
4. Untuk rekaman layar di mode survei, aktifkan penyamaran privasi:
   ```powershell
   .\findphone.exe --survey --redact
   ```

#### 4. Keterbatasan & Penanganan Masalah

- **Tidak Bisa Membunyikan Ponsel dari Jauh:** Pemindaian BLE pasif hanya membaca kekuatan sinyal RF dan tidak dapat memicu alarm di ponsel.
- **Hanya Estimasi Jarak (Tanpa Arah Kompas):** Satu antena Bluetooth laptop tidak bisa menentukan sudut datang sinyal. Melangkahlah beberapa meter ke satu arah lalu cek apakah tren RSSI menguat atau melemah.
- **Redaman Dalam Ruangan:** Jarak efektif berkisar 10–20 meter di ruang terbuka dan turun drastis bila terhalang dinding, furnitur, tas, saku, atau tubuh manusia.
- **Bluetooth Mati / Adaptor Tidak Ditemukan:** Bila muncul `Bluetooth Error`, pastikan Bluetooth berstatus **ON** di Windows Settings dan laptop mendukung mode BLE central.
- **Penghentian Darurat:** Tekan `Ctrl+C` kapan saja. Layar alternatif terminal, kursor, thread audio, dan watcher BLE akan ditutup bersih secara otomatis.

<a id="id-opsi"></a>
### Opsi CLI & Kontrol

| Opsi / Kontrol | Cakupan | Fungsi |
| :--- | :--- | :--- |
| `[TARGET]` | Argumen Posisi | Service UUID, nama perangkat, atau alamat MAC yang ingin dilacak. Jika kosong, menjalankan mode survei. |
| `-s`, `--survey` | Flag | Paksa masuk mode survei untuk menampilkan semua perangkat BLE sekitar (default tanpa target). |
| `-l`, `--list` | Flag | Tampilkan perangkat yang pernah tercatat di `~/.findphone_cache.json` tanpa memindai. |
| `--sound` | Mode Hunt | Aktifkan audio ritme proximity menggunakan Win32 `Beep`. |
| `--redact` | Mode Survei | Samarkan alamat MAC dan nama perangkat pada tabel survei. |
| `-u`, `--uuid <UUID>` | Mode Hunt | Tentukan target Service UUID secara eksplisit (UUID referensi default: `0000ffff-0000-1000-8000-00805f9b34fb`). |
| `--stale-timeout <SECS>` | Mode Hunt | Batas detik tanpa paket baru sebelum sinyal ditandai stale (default: `3.5`). |
| `-v`, `--version` | Global | Tampilkan `findphone 0.1.0` lalu keluar. |
| `-h`, `--help` | Global | Tampilkan panduan penggunaan, opsi, keterbatasan, dan contoh perintah. |
| `Ctrl+C` | Dalam Aplikasi | Hentikan pemindaian, matikan thread audio, dan pulihkan layar serta kursor terminal. |

<a id="id-arsitektur"></a>
### Arsitektur & Performa

Findphone-CLI dibangun dengan **Rust 2024 Edition** menjadi satu binary mandiri berukuran `870,912 byte` (`850.5 KB`) menggunakan profil rilis `opt-level = "z"`, `lto = true`, `codegen-units = 1`, `strip = true`, dan `panic = "abort"`.

- **Pemindaian BLE Asinkron ([src/scanner.rs](src/scanner.rs)):** Berlangganan event `CentralEvent::DeviceDiscovered` dan `DeviceUpdated` dari `btleplug` (WinRT) di atas runtime `tokio`. Penulisan cache ke disk dipindahkan ke `tokio::task::spawn_blocking` agar I/O file tidak memblokir worker BLE.
- **Pengolahan Sinyal ([src/hunt.rs](src/hunt.rs), [src/models.rs](src/models.rs)):** `RssiSmoother` menghitung EMA (`alpha = 0.35`) dari nilai dBm mentah beserta riwayat `VecDeque` berkapasitas 8. `HuntTracker` menangani pencocokan target, penentuan tier jarak, dan deteksi *stale timeout*.
- **Antarmuka Terminal Tanpa Kedip ([src/display.rs](src/display.rs)):** `LiveScreen` mengelola alternate screen `crossterm`, menyembunyikan kursor, menggambar ulang per baris, dan membersihkan tampilan melalui `Drop`. Saat startup di Windows, `SetConsoleOutputCP(65001)` dipanggil agar garis tabel UTF-8 dan bar sinyal (`█` / `░`) tampil rapi.
- **Worker Audio Terpisah ([src/sound.rs](src/sound.rs)):** Menjalankan Win32 `Beep` pada thread OS terpisah yang membaca `Arc<Mutex<SignalSnapshot>>` dan `AtomicBool`, dengan jeda bertahap `50 ms` agar suara berhenti seketika saat sinyal hilang atau `Ctrl+C` ditekan.
- **Cache Atomik ([src/cache.rs](src/cache.rs)):** Menulis JSON terformat ke file `.tmp` pendamping sebelum mengganti `~/.findphone_cache.json`, tetap kompatibel dengan skema cache versi sebelumnya.

```text
src/
├── main.rs      # Entrypoint Tokio
├── lib.rs       # Ekspor modul pustaka publik (dipakai oleh integration tests)
├── cli.rs       # Parser argumen Clap, inisialisasi UTF-8 Windows, orkestrasi survei/hunt
├── scanner.rs   # Watcher BLE WinRT btleplug dan pengirim callback
├── hunt.rs      # RssiSmoother (EMA + sliding window) dan HuntTracker
├── models.rs    # Ambang DistanceTier, DiscoveredDevice, CachedDevice, HuntState
├── display.rs   # LiveScreen crossterm, renderer tabel survei, panel hunt, dan tabel cache
├── sound.rs     # Thread worker Win32 Beep dan kalkulasi ritme audio
└── utils.rs     # Redaksi MAC/nama, normalisasi UUID, pembuat bar sinyal RSSI
tests/           # 17 integration test (cache, cli, hunt, integration, redact, smoothing)
```

<a id="id-faq"></a>
### FAQ

- **Mengapa tidak ada `.venv` atau ketergantungan Python lagi?**
  Proyek ini ditulis ulang dari Python (`bleak` + `rich`) ke Rust 2024 mandiri (`btleplug` + `crossterm`), memangkas ukuran folder dari `32.55 MB` (didominasi `.venv`) menjadi binary native `850.5 KB` dengan perilaku CLI dan format cache yang sama persis.
- **Apakah perlu dijalankan sebagai Administrator?**
  Tidak. Pemindaian BLE pasif melalui Windows WinRT berjalan normal di akun pengguna standar selama Bluetooth aktif di Windows Settings.
- **Apakah Findphone-CLI mengirim data Bluetooth ke internet?**
  Tidak. Seluruh pemindaian, smoothing RSSI, dan penyimpanan cache berjalan sepenuhnya lokal di komputer Anda. Satu-satunya file yang ditulis adalah `~/.findphone_cache.json`.
- **Mengapa Windows Defender atau SmartScreen kadang memberi peringatan pada file `.exe`?**
  Binary Rust yang dikompilasi lokal belum ditandatangani secara digital (*unsigned*). Anda dapat memverifikasi dan mengompilasinya sendiri langsung dari source memakai `cargo test` lalu `cargo build --release`.
- **Mengapa ponsel tidak selalu ditemukan lewat alamat MAC Bluetooth-nya?**
  Android dan iOS modern mengacak alamat MAC BLE secara berkala demi privasi. Gunakan aplikasi beacon BLE pendamping yang memancarkan Service UUID tetap atau nama perangkat lokal.

---

<p align="center"><em>“Native BLE signal tracking without runtime weight.”</em></p>

## License

MIT — see [Cargo.toml](Cargo.toml).
