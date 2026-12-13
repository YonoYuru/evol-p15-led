<div align="center">

# ⌨️ Colorful EVOL P15 — Keyboard LED Controller

**Controller RGB Keyboard Native (Rust + Win32 API) yang Ringan, Cepat, dan Dilengkapi Glass UI untuk Laptop Clevo / Colorful EVOL P15**

[![Built with Rust](https://img.shields.io/badge/Built%20with-Rust-orange?style=for-the-badge&logo=rust)](https://www.rust-lang.org/)
[![Platform](https://img.shields.io/badge/Platform-Windows%2010%20%2F%2011%20(x64)-0078D6?style=for-the-badge&logo=windows)](https://www.microsoft.com/windows)
[![Win32 Native](https://img.shields.io/badge/UI-Win32%20Glass%20%2F%20Acrylic-blueviolet?style=for-the-badge)](#)
[![EC Bridge](https://img.shields.io/badge/Hardware-InsydeDCHU%20EC-success?style=for-the-badge)](#)

*Pengganti utilitas Control Center bawaan Clevo/Colorful yang berat—tanpa Electron, tanpa background service boros RAM, dan langsung terhubung ke Embedded Controller.*

</div>

---

## 📑 Daftar Isi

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

---

## 📖 Tentang Proyek

**Colorful EVOL P15 LED Controller** adalah utilitas kontrol lampu latar (*backlight*) keyboard yang ditulis ulang dari nol menggunakan bahasa **Rust** dan **Win32 API murni**. 

Aplikasi bawaan pabrik biasanya berjalan di atas *framework* berat (.NET / WPF / Electron) yang memakan puluhan hingga ratusan megabita RAM hanya untuk mengatur warna keyboard, serta sering mengalami *bug* lampu mati permanen setelah laptop bangun dari mode *Sleep*. Proyek ini menyelesaikan masalah tersebut dengan berkomunikasi langsung ke *Embedded Controller* (EC) melalui pustaka `InsydeDCHU.dll` dalam ukuran biner yang sangat ringkas dan hemat sumber daya.

---

## ⚡ Perbandingan vs Control Center Bawaan

| Aspek | Control Center Bawaan | Colorful EVOL P15 LED (Rust) |
| :--- | :--- | :--- |
| **Teknologi UI** | .NET / WPF / WebView | Win32 API Native + DWM Acrylic |
| **Konsumsi RAM** | ~80 – 250 MB | **~2 – 5 MB** |
| **Beban CPU (Idle)** | 1% – 3% (polling terus-menerus) | **~0% (Adaptive Sleep & Event Hook)** |
| **Custom Presets** | Terbatas / Kaku | **Bebas tanpa batas + Shortcut per preset** |
| **Auto-Off Saat Idle** | Tidak ada / Terbatas | **Ada (Pilih: Semua Input atau Keyboard Saja)** |
| **Fix Bug Sleep/Wake** | Sering gagal menyala setelah Sleep | **Otomatis Re-apply + Tombol Paksa Refresh** |
| **Transparansi Window** | Tidak ada | **Glass UI + Slider Opacity (0% beban GPU)** |

---

## ✨ Fitur Utama

### 1. 🪟 Glass / Acrylic UI dengan Pengatur Transparansi
* Menggunakan efek *Acrylic/Glass* native Windows 11 (`DWMWA_SYSTEMBACKDROP_TYPE`) yang dapat diaktifkan atau dimatikan sesuai selera.
* Dilengkapi *slider* tingkat transparansi (`WS_EX_LAYERED`) dari `100` hingga `255` secara *real-time* tanpa membebani GPU maupun RAM.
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
Mematikan lampu keyboard secara otomatis saat laptop tidak digunakan (rentang waktu dapat diatur presisi dari `5 detik` hingga `60 menit 59 detik`), lalu menyalakannya kembali seketika saat pengguna kembali aktif.
* **Semua Interaksi (`AllInput`):** Menggunakan `GetLastInputInfo` untuk mendeteksi aktivitas keyboard maupun pergerakan/klik mouse.
* **Hanya Keyboard (`KeyboardOnly`):** Menggunakan *Low-Level Keyboard Hook* (`WH_KEYBOARD_LL`) yang berjalan secara *event-driven* (0% CPU saat diam). Sangat berguna saat menonton film atau saat mouse tersenggol tanpa sengaja—lampu tetap mati hingga ada tombol keyboard yang ditekan.

### 5. 🌅 Transisi Halus & Perbaikan Bug Sleep/Wake
* **Smooth Fade-In & Fade-Out:** Gradasi kecerahan 15 langkah yang halus saat menyalakan LED, mematikan LED, masuk mode *idle*, maupun bangun dari *Sleep*.
* **Auto Re-apply on Wake:** Mendengarkan sinyal sistem `WM_POWERBROADCAST` (`PBT_APMRESUMEAUTOMATIC` / `PBT_APMRESUMESUSPEND`) untuk menginisialisasi ulang EC secara otomatis setelah laptop bangun dari *Sleep/Hibernate*.

### 6. 🚀 Arsitektur Hemat Daya & System Tray
* Berjalan senyap di *System Tray* dengan opsi **Start Minimized** dan **Run on Windows Startup** (via `HKCU\...\Run`).
* Menggunakan **Adaptive Sleep Loop**: *background thread* tidur selama `1000ms` saat mode `Static` atau LED mati, dan hanya berjalan pada `120ms` ketika mode animasi (`Breathing`, `Color Cycle`, `Wave`) aktif.
* *Timer* pembaruan UI otomatis dihentikan (`KillTimer`) saat jendela dashboard disembunyikan ke *System Tray*.

---

## 📁 Isi & Struktur Repositori

```text
├── build.rs            # Build script untuk menyematkan manifest Windows Common Controls v6
├── Cargo.toml          # Konfigurasi dependensi & optimasi ukuran binary (LTO, opt-level="z", strip)
├── InsydeDCHU.dll      # Library antarmuka komunikasi ke Clevo Embedded Controller
├── ready-use.exe    # Binary aplikasi siap pakai untuk Windows x64
└── src/
    ├── main.rs         # Entry point, background worker (adaptive sleep), & menu System Tray
    ├── gui.rs          # Antarmuka Win32 Native, Glass UI, Color Picker, & registrasi Global Hotkeys
    ├── clevo_ec.rs     # Wrapper FFI aman ke SetDCHU_Data (kontrol warna, kecerahan, & fade)
    ├── config.rs       # Serialisasi konfigurasi TOML (%APPDATA%\EvolP15Led) & Windows Startup
    └── idle.rs         # Deteksi waktu idle (GetLastInputInfo & Low-Level Keyboard Hook)
```

---

## 🚀 Cara Penggunaan & Instalasi

### Opsi 1: Langsung Pakai (Tanpa Compile)
1. Unduh file **`evol_p15_led.exe`** dan **`InsydeDCHU.dll`** dari repositori ini (atau dari halaman **[Releases](../../releases)**).
2. Letakkan kedua file tersebut **di dalam satu folder yang sama** (misalnya di `C:\Program Files\CLEVO_KeyboardColour\` atau folder khusus seperti `C:\Tools\EvolP15Led\`).
3. Klik dua kali **`evol_p15_led.exe`**. Aplikasi akan berjalan dan ikon oranye akan muncul di **System Tray** (pojok kanan bawah taskbar).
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

---

## 🖥️ Panduan Antarmuka & System Tray

### Menu Klik Kanan System Tray
* **Open Dashboard:** Menampilkan jendela kontrol utama.
* **Toggle LED (On / Off):** Menyalakan atau mematikan lampu keyboard seketika.
* **Preset 1 / 2 / 3:** Menerapkan 3 preset teratas secara cepat tanpa membuka dashboard.
* **Toggle Idle Auto-Off:** Mengaktifkan/menonaktifkan fitur mati otomatis saat idle.
* **Paksa Refresh LED (Fix Bug):** Melakukan reset dan inisialisasi ulang ke EC jika lampu keyboard macet.
* **Exit:** Menutup aplikasi sepenuhnya dari memori.

> **Tip:** Menekan tombol tutup (**X**) pada pojok kanan atas jendela dashboard **tidak** mematikan aplikasi, melainkan menyembunyikannya kembali ke *System Tray* agar tetap hemat sumber daya.

---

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

---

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

---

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

---

## 🛠️ Troubleshooting (Pemecahan Masalah)

* **Muncul pesan `Gagal memuat InsydeDCHU.dll` saat aplikasi dijalankan:**
  Pastikan file `InsydeDCHU.dll` berada di folder yang **persis sama** dengan `evol_p15_led.exe` (atau di `C:\Program Files\CLEVO_KeyboardColour\`). Pastikan juga arsitektur DLL dan `.exe` sama-sama **64-bit (x64)**.
* **Lampu keyboard tidak menyala setelah laptop bangun dari Sleep:**
  Pastikan opsi **Re-apply profile on wake from Sleep** dicentang, atau klik tombol **Paksa Refresh LED (Fix Sleep Bug)** di dashboard / menu System Tray.
* **Efek Glass/Acrylic tidak terlihat transparan:**
  Efek *System Backdrop* (`DWMWA_SYSTEMBACKDROP_TYPE`) memerlukan **Windows 11** dengan efek transparansi Windows aktif (*Settings > Personalization > Colors > Transparency effects*). Pada **Windows 10**, pengaturan *slider* **Transparansi Window** tetap berfungsi normal.
* **Shortcut global tidak merespons di dalam game tertentu:**
  Beberapa game yang berjalan sebagai *Administrator* memblokir *hotkey* dari aplikasi pengguna biasa. Jalankan `evol_p15_led.exe` dengan hak akses yang setara jika diperlukan.

---

## ⚠️ Disclaimer

Aplikasi ini berinteraksi langsung dengan *Embedded Controller* (EC) perangkat keras menggunakan pustaka `InsydeDCHU.dll` bawaan Clevo/Insyde. Gunakan dengan bijak pada seri laptop yang kompatibel (Colorful EVOL P15 atau laptop berbasis Clevo dengan kontrol RGB zona tunggal).