<div align="center">

# ⌨️ Colorful EVOL P15 — Keyboard LED Controller

**Lightweight, Fast Native Rust RGB Keyboard Controller with Glass UI for Clevo / Colorful EVOL P15 Laptops**  
*Controller RGB Keyboard Native (Rust + Win32 API) yang Ringan, Cepat, dan Dilengkapi Glass UI untuk Laptop Clevo / Colorful EVOL P15*

[![Built with Rust](https://img.shields.io/badge/Built%20with-Rust-orange?style=for-the-badge&logo=rust)](https://www.rust-lang.org/)
[![Platform](https://img.shields.io/badge/Platform-Windows%2010%20%2F%2011%20(x64)-0078D6?style=for-the-badge&logo=windows)](https://www.microsoft.com/windows)
[![Win32 Native](https://img.shields.io/badge/UI-Win32%20Glass%20%2F%20Acrylic-blueviolet?style=for-the-badge)](#)
[![EC Bridge](https://img.shields.io/badge/Hardware-InsydeDCHU%20EC-success?style=for-the-badge)](#)

🌐 **Language / Bahasa:** [🇮🇩 Bahasa Indonesia](#-bahasa-indonesia) | [🇬🇧 English](#-english)

</div>

---

# 🇮🇩 Bahasa Indonesia

*Pengganti utilitas Control Center bawaan Clevo/Colorful yang berat—tanpa Electron, tanpa background service boros RAM, dan langsung terhubung ke Embedded Controller.*

## 📑 Daftar Isi (ID)
1. [Tentang Proyek](#-tentang-proyek)
2. [Perbandingan vs Control Center Bawaan](#-perbandingan-vs-control-center-bawaan)
3. [Fitur Utama](#-fitur-utama)
4. [Isi & Struktur Repositori](#-isi--struktur-repositori)
5. [Cara Penggunaan & Instalasi](#-cara-penggunaan--instalasi)
6. [Panduan Antarmuka & System Tray](#-panduan-antarmuka--system-tray)
7. [Daftar Shortcut Global](#-daftar-shortcut-global)
8. [Konfigurasi (`config.toml`)](#-konfigurasi-configtoml)
9. [Cara Kerja Teknis (Clevo EC Protocol)](#-cara-kerja-teknis-clevo-ec-protocol)
10. [Troubleshooting (Pemecahan Masalah)](#-troubleshooting-pemecahan-masalah)
11. [Disclaimer](#-disclaimer)

## 📖 Tentang Proyek

**Colorful EVOL P15 LED Controller** adalah utilitas kontrol lampu latar (*backlight*) keyboard yang ditulis ulang dari nol menggunakan bahasa **Rust** dan **Win32 API murni**.

Aplikasi bawaan pabrik umumnya berjalan di atas *framework* berat (.NET / WPF / Electron) yang memakan puluhan hingga ratusan megabita RAM hanya untuk mengatur warna keyboard, serta sering mengalami *bug* lampu mati permanen setelah laptop bangun dari mode *Sleep*. Proyek ini menyelesaikan masalah tersebut dengan berkomunikasi langsung ke *Embedded Controller* (EC) melalui pustaka `InsydeDCHU.dll` dalam ukuran biner yang ringkas dan hemat sumber daya.

## ⚡ Perbandingan vs Control Center Bawaan

| Aspek | Control Center Bawaan | Colorful EVOL P15 LED (Rust) |
| :--- | :--- | :--- |
| **Teknologi UI** | .NET / WPF / WebView | Win32 API Native + DWM Acrylic |
| **Konsumsi RAM** | ~80 – 250 MB | **~2 – 5 MB** |
| **Beban CPU (Idle)** | ~1% – 3% (polling terus-menerus) | **~0% (Adaptive Sleep & Event Hook)** |
| **Custom Presets** | Terbatas / Kaku | **Bebas tanpa batas + Shortcut per preset** |
| **Auto-Off Saat Idle** | Tidak ada / Terbatas | **Ada (Pilih: Semua Input atau Keyboard Saja)** |
| **Fix Bug Sleep/Wake** | Sering gagal menyala setelah Sleep | **Otomatis Re-apply + Tombol Paksa Refresh** |
| **Transparansi Window** | Tidak ada | **Glass UI + Slider Opacity (beban GPU minimal)** |

## ✨ Fitur Utama

### 1. 🪟 Glass / Acrylic UI dengan Pengatur Transparansi
* Menggunakan efek *Acrylic/Glass* native Windows 11 (`DWMWA_SYSTEMBACKDROP_TYPE`) yang dapat diaktifkan atau dimatikan sesuai selera.
* Dilengkapi *slider* tingkat transparansi (`WS_EX_LAYERED`) dari `100` hingga `255` secara *real-time* dengan beban GPU maupun RAM yang sangat minimal.
* Menyertakan manifest *Windows Common Controls v6* lewat `build.rs` sehingga seluruh elemen tombol, *slider*, dan *dropdown* tampil dengan gaya visual Windows modern.

### 2. 🎨 Kontrol Pencahayaan & Warna Presisi
* **5 Mode Pencahayaan:**
  * `Static Color` — Warna solid dengan *EC Keep-Alive* setiap 10 detik agar lampu tidak redup sendiri.
  * `Breathing` — Efek denyut kecerahan halus berbasis gelombang sinus.
  * `Color Cycle` — Transisi spektrum warna RGB berputar otomatis.
  * `Wave` — Efek gelombang warna berkelanjutan.
  * `Off` — Mematikan pencahayaan keyboard sepenuhnya.
* **Kontrol Warna Fleksibel:** *Slider* terpisah untuk Red, Green, Blue (0–255) lengkap dengan pratinjau nilai Hex (`#RRGGBB`), 6 tombol warna cepat (*Orange, Cyan, White, Red, Green, Purple*), serta *Windows Native Color Picker* dengan 16 slot warna kustom.

### 3. 🔖 Custom Presets Dinamis & Shortcut Bebas
* Tambah, perbarui, dan hapus profil pencahayaan (*Preset*) secara bebas tanpa batasan jumlah slot.
* Setiap preset menyimpan seluruh parameter (Mode, RGB, Brightness, dan Effect Speed) beserta kombinasi **Global Hotkey** masing-masing (kombinasi `Ctrl`, `Alt`, `Shift` + tombol `0–9`, `F1–F12`, `Numpad 1–9`, atau `A–Z`).

### 4. 💤 Smart Idle Auto-Off (2 Mode Deteksi)
Mematikan lampu keyboard secara otomatis saat laptop tidak digunakan (rentang waktu dapat diatur presisi dari `5 detik` hingga `60 menit 59 detik`), lalu menyalakannya kembali saat pengguna kembali aktif.
* **Semua Interaksi (`AllInput`):** Menggunakan `GetLastInputInfo` untuk mendeteksi aktivitas keyboard maupun pergerakan/klik mouse.
* **Hanya Keyboard (`KeyboardOnly`):** Menggunakan *Low-Level Keyboard Hook* (`WH_KEYBOARD_LL`) yang berjalan secara *event-driven* (~0% CPU saat diam). Sangat berguna saat menonton film atau saat mouse tersenggol tanpa sengaja—lampu tetap mati hingga ada tombol keyboard yang ditekan.

### 5. 🌅 Transisi Halus & Perbaikan Bug Sleep/Wake
* **Smooth Fade-In & Fade-Out:** Gradasi kecerahan 15 langkah yang halus saat menyalakan LED, mematikan LED, masuk mode *idle*, maupun bangun dari *Sleep*.
* **Auto Re-apply on Wake:** Mendengarkan sinyal sistem `WM_POWERBROADCAST` (`PBT_APMRESUMEAUTOMATIC` / `PBT_APMRESUMESUSPEND`) untuk menginisialisasi ulang EC secara otomatis setelah laptop bangun dari *Sleep/Hibernate*.

### 6. 🚀 Arsitektur Hemat Daya & System Tray
* Berjalan senyap di *System Tray* dengan opsi **Start Minimized** dan **Run on Windows Startup** (via `HKCU\...\Run`).
* Menggunakan **Adaptive Sleep Loop**: *background thread* tidur selama `1000ms` saat mode `Static` atau LED mati, dan hanya berjalan pada `120ms` ketika mode animasi (`Breathing`, `Color Cycle`, `Wave`) aktif.
* *Timer* pembaruan UI otomatis dihentikan (`KillTimer`) saat jendela dashboard disembunyikan ke *System Tray*.

## 📁 Isi & Struktur Repositori

```text
├── build.rs            # Build script untuk menyematkan manifest Windows Common Controls v6
├── Cargo.toml          # Konfigurasi dependensi & optimasi ukuran binary (LTO, opt-level="z", strip)
├── InsydeDCHU.dll      # Library antarmuka komunikasi ke Clevo Embedded Controller
├── ready-use.exe       # Binary aplikasi siap pakai untuk Windows x64
└── src/
    ├── main.rs         # Entry point, background worker (adaptive sleep), & menu System Tray
    ├── gui.rs          # Antarmuka Win32 Native, Glass UI, Color Picker, & registrasi Global Hotkeys
    ├── clevo_ec.rs     # Wrapper FFI aman ke SetDCHU_Data (kontrol warna, kecerahan, & fade)
    ├── config.rs       # Serialisasi konfigurasi TOML (%APPDATA%\EvolP15Led) & Windows Startup
    └── idle.rs         # Deteksi waktu idle (GetLastInputInfo & Low-Level Keyboard Hook)
```

## 🚀 Cara Penggunaan & Instalasi

### Opsi 1: Langsung Pakai (Tanpa Compile)
1. Unduh paket rilis siap pakai (`.zip`) dari halaman **[Releases](../../releases)**, atau unduh file **`ready-use.exe`** dan **`InsydeDCHU.dll`** langsung dari repositori ini.
2. Ekstrak dan letakkan kedua file tersebut **di dalam satu folder yang sama** (misalnya di `C:\Tools\EvolP15Led\`).
3. Klik dua kali **`ready-use.exe`**. Aplikasi akan berjalan dan ikon oranye akan muncul di **System Tray** (pojok kanan bawah taskbar).
4. Klik kanan ikon di System Tray, lalu pilih **Open Dashboard** untuk membuka jendela pengaturan.

### Opsi 2: Compile Sendiri dari Source Code

#### Prasyarat Build
* **Rust Toolchain** (`x86_64-pc-windows-gnu`) terpasang melalui [rustup.rs](https://rustup.rs/).
* Utilitas **`windres`** (bawaan MinGW-w64 / LLVM-MinGW) tersedia di `PATH` sistem untuk mengompilasi *manifest resource* di `build.rs`.

#### Langkah Kompilasi
```bash
# 1. Clone repositori
git clone https://github.com/USERNAME_KAMU/NAMA_REPO_KAMU.git
cd NAMA_REPO_KAMU

# 2. Build versi rilis teroptimasi
cargo build --release
```
Hasil kompilasi akan tersimpan di `target/release/evol_p15_led.exe`. Salin file `.exe` tersebut ke folder yang sama dengan `InsydeDCHU.dll`.

> **Catatan untuk Pengguna Toolchain GNU (`x86_64-pc-windows-gnu`):** Pastikan folder proyek berada di direktori yang **tidak mengandung spasi** (misalnya `C:\dev\evol_p15_led`, bukan di dalam `C:\Program Files\...`) saat menjalankan `cargo build --release` agar linker tidak gagal membaca argumen path.

## 🖥️ Panduan Antarmuka & System Tray

### Menu Klik Kanan System Tray
* **Open Dashboard:** Menampilkan jendela kontrol utama.
* **Toggle LED (On / Off):** Menyalakan atau mematikan lampu keyboard seketika.
* **Preset 1 / 2 / 3:** Menerapkan 3 preset teratas secara cepat tanpa membuka dashboard.
* **Toggle Idle Auto-Off:** Mengaktifkan/menonaktifkan fitur mati otomatis saat idle.
* **Paksa Refresh LED (Fix Bug):** Melakukan reset dan inisialisasi ulang ke EC jika lampu keyboard macet.
* **Exit:** Menutup aplikasi sepenuhnya dari memori.

> **Tip:** Menekan tombol tutup (**X**) pada pojok kanan atas jendela dashboard **tidak** mematikan aplikasi, melainkan menyembunyikannya kembali ke *System Tray* agar tetap hemat sumber daya.

## ⌨️ Daftar Shortcut Global

Shortcut berikut bekerja secara global di seluruh aplikasi Windows selama fitur **Aktifkan Semua Global Shortcuts** dicentang:

| Shortcut Default | Fungsi | Keterangan |
| :--- | :--- | :--- |
| `Ctrl` + `Alt` + `1` | Aktifkan Preset 1 (**Gaming**) | Dapat diubah per preset di dashboard |
| `Ctrl` + `Alt` + `2` | Aktifkan Preset 2 (**Office**) | Dapat diubah per preset di dashboard |
| `Ctrl` + `Alt` + `3` | Aktifkan Preset 3 (**Night**) | Dapat diubah per preset di dashboard |
| `Ctrl` + `Alt` + `0` | **Toggle Power** (On / Off) | Tombol pemicu dapat diganti ke `L` atau `F4` |
| `Ctrl` + `Alt` + `▲` | **Brightness Up** (+10%) | Menaikkan tingkat kecerahan LED |
| `Ctrl` + `Alt` + `▼` | **Brightness Down** (-10%) | Menurunkan tingkat kecerahan LED |

> Modifier global untuk *Toggle* dan *Brightness* dapat diganti antara **`Ctrl + Alt`**, **`Ctrl + Shift`**, atau **`Alt + Shift`**.

## ⚙️ Konfigurasi (`config.toml`)

Seluruh pengaturan, status startup, transparansi UI, hingga daftar preset kustom disimpan secara otomatis dalam format TOML di:
```text
%APPDATA%\EvolP15Led\config.toml
```

Contoh struktur isi `config.toml`:
```toml
enabled = true
mode = "Static"
r = 255
g = 85
b = 0
brightness = 204
effect_speed = 5
idle_enabled = true
idle_timeout_secs = 300
idle_detect_mode = "AllInput"
fade_in = true
fade_out = true
run_on_startup = true
start_minimized = true
reapply_on_wake = true
ui_opacity = 230
ui_mica_glass = true

[[presets]]
name = "Gaming"
mode = "Static"
r = 255
g = 0
b = 0
brightness = 255
effect_speed = 5
hotkey_mods = 3
hotkey_vk = 49
```

## 🔧 Cara Kerja Teknis (Clevo EC Protocol)

Aplikasi ini memanggil fungsi ekspor `SetDCHU_Data` dari `InsydeDCHU.dll` dengan *command ID* `103` dan *payload* 4-byte (`[u8; 4]`):

* **Mengatur Warna RGB (`0xF0`):**
  ```rust
  // Urutan byte Clevo EC adalah [Green, Red, Blue, Command]
  send_kb_cmd([g, r, b, 0xF0]);
  ```
* **Mengatur Kecerahan (`0xF4`):**
  ```rust
  // Level kecerahan 0 (mati) hingga 255 (maksimal)
  send_kb_cmd([level, 0x00, 0x00, 0xF4]);
  ```

## 🛠️ Troubleshooting (Pemecahan Masalah)

* **Muncul pop-up `Gagal memuat InsydeDCHU.dll` saat aplikasi dijalankan:**
  Pastikan file `InsydeDCHU.dll` berada di folder yang **persis sama** dengan `ready-use.exe`. Pastikan juga arsitektur DLL dan `.exe` sama-sama **64-bit (x64)** serta driver Clevo Control Center sudah terpasang.
* **Lampu keyboard tidak menyala setelah laptop bangun dari Sleep:**
  Pastikan opsi **Re-apply profile on wake from Sleep** dicentang, atau klik tombol **Paksa Refresh LED (Fix Sleep Bug)** di dashboard / menu System Tray.
* **Efek Glass/Acrylic tidak terlihat transparan:**
  Efek *System Backdrop* (`DWMWA_SYSTEMBACKDROP_TYPE`) memerlukan **Windows 11** dengan efek transparansi Windows aktif (*Settings > Personalization > Colors > Transparency effects*). Pada **Windows 10**, pengaturan *slider* **Transparansi Window** tetap berfungsi normal.
* **Shortcut global tidak merespons di dalam game tertentu:**
  Beberapa game yang berjalan sebagai *Administrator* memblokir *hotkey* dari aplikasi pengguna biasa. Jalankan `ready-use.exe` sebagai *Administrator* jika diperlukan.

## ⚠️ Disclaimer

Aplikasi ini berinteraksi langsung dengan *Embedded Controller* (EC) perangkat keras menggunakan pustaka `InsydeDCHU.dll` bawaan Clevo/Insyde. Gunakan dengan bijak pada seri laptop yang kompatibel (Colorful EVOL P15 atau laptop berbasis Clevo dengan kontrol RGB zona tunggal).

---
---

# 🇬🇧 English

*A lightweight replacement for the bloated stock Clevo/Colorful Control Center—no Electron, no heavy background services, and direct communication with the Embedded Controller.*

## 📑 Table of Contents (EN)
1. [About the Project](#-about-the-project)
2. [Comparison vs Stock Control Center](#-comparison-vs-stock-control-center)
3. [Key Features](#-key-features)
4. [Repository Structure](#-repository-structure)
5. [Installation & Usage](#-installation--usage)
6. [UI & System Tray Guide](#-ui--system-tray-guide)
7. [Global Keyboard Shortcuts](#-global-keyboard-shortcuts)
8. [Configuration (`config.toml`)](#-configuration-configtoml)
9. [Technical Details (Clevo EC Protocol)](#-technical-details-clevo-ec-protocol)
10. [Troubleshooting](#-troubleshooting)
11. [Disclaimer](#-disclaimer-1)

## 📖 About the Project

**Colorful EVOL P15 LED Controller** is a keyboard backlight control utility rewritten from scratch in **Rust** using pure **Win32 API**.

Stock OEM utilities typically rely on heavy frameworks (.NET / WPF / Electron) that consume tens to hundreds of megabytes of RAM just to manage keyboard lighting, and frequently suffer from a bug where the backlight stays permanently off after waking from Sleep. This project solves those issues by communicating directly with the *Embedded Controller* (EC) via `InsydeDCHU.dll` in a compact, resource-efficient binary.

## ⚡ Comparison vs Stock Control Center

| Feature | Stock Control Center | Colorful EVOL P15 LED (Rust) |
| :--- | :--- | :--- |
| **UI Technology** | .NET / WPF / WebView | Native Win32 API + DWM Acrylic |
| **RAM Usage** | ~80 – 250 MB | **~2 – 5 MB** |
| **CPU Load (Idle)** | ~1% – 3% (constant polling) | **~0% (Adaptive Sleep & Event Hook)** |
| **Custom Presets** | Limited / Rigid | **Unlimited + Custom Shortcut per preset** |
| **Idle Auto-Off** | None / Limited | **Yes (All Input or Keyboard Only)** |
| **Sleep/Wake Bug Fix** | Often fails to turn back on | **Auto Re-apply + Force Refresh Button** |
| **Window Transparency** | None | **Glass UI + Opacity Slider (minimal GPU load)** |

## ✨ Key Features

### 1. 🪟 Glass / Acrylic UI with Transparency Control
* Supports native Windows 11 *Acrylic/Glass* backdrop (`DWMWA_SYSTEMBACKDROP_TYPE`), toggleable anytime.
* Includes a real-time window opacity slider (`WS_EX_LAYERED`, `100` to `255`) with minimal GPU and RAM overhead.
* Embeds the *Windows Common Controls v6* manifest via `build.rs` for modern native Windows visual styling.

### 2. 🎨 Precision Lighting & Color Controls
* **5 Lighting Modes:**
  * `Static Color` — Solid color with a 10-second *EC Keep-Alive* heartbeat to prevent hardware auto-dimming.
  * `Breathing` — Smooth sine-wave brightness pulsing.
  * `Color Cycle` — Smooth automatic RGB spectrum cycling.
  * `Wave` — Continuous color wave transition.
  * `Off` — Completely disables keyboard backlighting.
* **Flexible Color Selection:** Individual Red, Green, Blue sliders (0–255) with live Hex preview (`#RRGGBB`), 6 quick-color presets (*Orange, Cyan, White, Red, Green, Purple*), and the *Windows Native Color Picker* with 16 custom color slots.

### 3. 🔖 Dynamic Custom Presets & Free Shortcuts
* Create, update, and delete unlimited lighting profiles (*Presets*).
* Each preset stores its own Mode, RGB values, Brightness, Effect Speed, and custom **Global Hotkey** combination (`Ctrl`, `Alt`, `Shift` + `0–9`, `F1–F12`, `Numpad 1–9`, or `A–Z`).

### 4. 💤 Smart Idle Auto-Off (2 Detection Modes)
Automatically turns off the keyboard backlight after a configurable period of inactivity (`5 seconds` up to `60 minutes 59 seconds`) and instantly restores it upon user activity.
* **All Input (`AllInput`):** Uses `GetLastInputInfo` to monitor both keyboard and mouse activity.
* **Keyboard Only (`KeyboardOnly`):** Uses a *Low-Level Keyboard Hook* (`WH_KEYBOARD_LL`) that is strictly event-driven (~0% CPU when idle). Ideal while watching movies or when the mouse gets bumped accidentally—lights stay off until a key is pressed.

### 5. 🌅 Smooth Transitions & Sleep/Wake Bug Fix
* **Smooth Fade-In & Fade-Out:** 15-step smooth brightness ramping when turning LEDs on/off, entering idle mode, or waking from Sleep.
* **Auto Re-apply on Wake:** Listens to `WM_POWERBROADCAST` (`PBT_APMRESUMEAUTOMATIC` / `PBT_APMRESUMESUSPEND`) to automatically re-initialize the EC after resuming from Sleep/Hibernate.

### 6. 🚀 Power-Efficient Architecture & System Tray
* Runs silently in the **System Tray** with **Start Minimized** and **Run on Windows Startup** (`HKCU\...\Run`) options.
* Uses an **Adaptive Sleep Loop**: the background worker sleeps for `1000ms` in `Static` or `Off` mode, waking at `120ms` only when animated effects (`Breathing`, `Color Cycle`, `Wave`) are active.
* UI refresh timers are automatically killed (`KillTimer`) while the dashboard window is hidden in the System Tray.

## 📁 Repository Structure

```text
├── build.rs            # Build script embedding Windows Common Controls v6 manifest
├── Cargo.toml          # Dependencies & release binary size optimizations (LTO, opt-level="z", strip)
├── InsydeDCHU.dll      # Interface library communicating with the Clevo Embedded Controller
├── ready-use.exe       # Pre-compiled ready-to-use Windows x64 binary
└── src/
    ├── main.rs         # Entry point, adaptive sleep worker, & System Tray menu
    ├── gui.rs          # Native Win32 UI, Glass UI, Color Picker, & Global Hotkey registration
    ├── clevo_ec.rs     # Safe FFI wrapper around SetDCHU_Data (color, brightness, & fade)
    ├── config.rs       # TOML config serialization (%APPDATA%\EvolP15Led) & Windows Startup
    └── idle.rs         # Idle detection (GetLastInputInfo & Low-Level Keyboard Hook)
```

## 🚀 Installation & Usage

### Option 1: Ready-to-Use Binary (No Compilation Required)
1. Download the pre-packaged release (`.zip`) from **[Releases](../../releases)**, or download **`ready-use.exe`** and **`InsydeDCHU.dll`** directly from this repository.
2. Extract and place both files **in the exact same folder** (e.g., `C:\Tools\EvolP15Led\`).
3. Double-click **`ready-use.exe`**. The app will start in the background and place an orange icon in your **System Tray** (bottom-right taskbar).
4. Right-click the System Tray icon and select **Open Dashboard** to open the control window.

### Option 2: Build from Source

#### Build Prerequisites
* **Rust Toolchain** (`x86_64-pc-windows-gnu`) installed via [rustup.rs](https://rustup.rs/).
* **`windres`** utility (included with MinGW-w64 / LLVM-MinGW) available in your system `PATH` to compile the manifest resource in `build.rs`.

#### Build Steps
```bash
# 1. Clone the repository
git clone https://github.com/YonoYuru/evol-p15-led.git
cd evol-p15-led

# 2. Build optimized release binary
cargo build --release
```
The compiled binary will be located at `target/release/evol_p15_led.exe`. Copy it into the same directory as `InsydeDCHU.dll`.

> **Note for GNU Toolchain Users (`x86_64-pc-windows-gnu`):** Keep the project folder in a directory path **without spaces** (e.g., `C:\dev\evol_p15_led`, not inside `C:\Program Files\...`) when running `cargo build --release` to avoid linker path splitting issues.

## 🖥️ UI & System Tray Guide

### System Tray Right-Click Menu
* **Open Dashboard:** Opens the main control window.
* **Toggle LED (On / Off):** Instantly switches keyboard lighting on or off.
* **Preset 1 / 2 / 3:** Quickly applies your top 3 presets without opening the dashboard.
* **Toggle Idle Auto-Off:** Enables or disables idle auto-shutoff.
* **Paksa Refresh LED (Fix Bug):** Forces an EC reset and re-initialization if the backlight gets stuck.
* **Exit:** Completely exits the application.

> **Tip:** Clicking the close button (**X**) on the dashboard window hides it back to the **System Tray** rather than terminating the process.

## ⌨️ Global Keyboard Shortcuts

These hotkeys work system-wide across Windows while **Aktifkan Semua Global Shortcuts** is enabled:

| Default Shortcut | Action | Notes |
| :--- | :--- | :--- |
| `Ctrl` + `Alt` + `1` | Activate Preset 1 (**Gaming**) | Customizable per preset in dashboard |
| `Ctrl` + `Alt` + `2` | Activate Preset 2 (**Office**) | Customizable per preset in dashboard |
| `Ctrl` + `Alt` + `3` | Activate Preset 3 (**Night**) | Customizable per preset in dashboard |
| `Ctrl` + `Alt` + `0` | **Toggle Power** (On / Off) | Trigger key can be changed to `L` or `F4` |
| `Ctrl` + `Alt` + `▲` | **Brightness Up** (+10%) | Increases LED brightness |
| `Ctrl` + `Alt` + `▼` | **Brightness Down** (-10%) | Decreases LED brightness |

> Global modifiers for *Toggle* and *Brightness* can be switched between **`Ctrl + Alt`**, **`Ctrl + Shift`**, or **`Alt + Shift`**.

## ⚙️ Configuration (`config.toml`)

All settings, startup flags, UI transparency, and custom presets are automatically saved in TOML format at:
```text
%APPDATA%\EvolP15Led\config.toml
```

Example `config.toml` structure:
```toml
enabled = true
mode = "Static"
r = 255
g = 85
b = 0
brightness = 204
effect_speed = 5
idle_enabled = true
idle_timeout_secs = 300
idle_detect_mode = "AllInput"
fade_in = true
fade_out = true
run_on_startup = true
start_minimized = true
reapply_on_wake = true
ui_opacity = 230
ui_mica_glass = true

[[presets]]
name = "Gaming"
mode = "Static"
r = 255
g = 0
b = 0
brightness = 255
effect_speed = 5
hotkey_mods = 3
hotkey_vk = 49
```

## 🔧 Technical Details (Clevo EC Protocol)

This utility invokes the exported `SetDCHU_Data` function from `InsydeDCHU.dll` with command ID `103` and a 4-byte payload (`[u8; 4]`):

* **Set RGB Color (`0xF0`):**
  ```rust
  // Clevo EC byte order is [Green, Red, Blue, Command]
  send_kb_cmd([g, r, b, 0xF0]);
  ```
* **Set Brightness (`0xF4`):**
  ```rust
  // Brightness level from 0 (off) to 255 (max)
  send_kb_cmd([level, 0x00, 0x00, 0xF4]);
  ```

## 🛠️ Troubleshooting

* **Pop-up `Gagal memuat InsydeDCHU.dll` appears on startup:**
  Ensure `InsydeDCHU.dll` is placed in the **exact same folder** as `ready-use.exe`, both files are **64-bit (x64)**, and the stock Clevo Control Center / Keyboard driver is installed.
* **Keyboard backlight stays off after waking from Sleep:**
  Make sure **Re-apply profile on wake from Sleep** is checked, or click **Paksa Refresh LED (Fix Sleep Bug)** in the dashboard or System Tray menu.
* **Glass/Acrylic effect is not transparent:**
  The *System Backdrop* effect (`DWMWA_SYSTEMBACKDROP_TYPE`) requires **Windows 11** with transparency effects enabled (*Settings > Personalization > Colors > Transparency effects*). On **Windows 10**, the **Window Transparency** opacity slider still works normally.
* **Global hotkeys do not respond inside certain games:**
  Games running with *Administrator* privileges block standard user-level hotkeys. Run `ready-use.exe` as *Administrator* if needed.

## ⚠️ Disclaimer

This software communicates directly with the hardware *Embedded Controller* (EC) using the official `InsydeDCHU.dll` library provided by Clevo/Insyde. Use at your own discretion on compatible hardware (Colorful EVOL P15 or Clevo-based laptops with single-zone RGB keyboard lighting).