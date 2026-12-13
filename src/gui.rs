use crate::config::{IdleDetectMode, LedMode, Preset};
use crate::AppState;
use std::sync::{Arc, Mutex, OnceLock};
use windows::core::{w, HSTRING};
use windows::Win32::Foundation::{COLORREF, HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows::Win32::Graphics::Dwm::{
    DwmSetWindowAttribute, DWMWINDOWATTRIBUTE, DWMWA_USE_IMMERSIVE_DARK_MODE,
};
use windows::Win32::Graphics::Gdi::{
    BeginPaint, CreateFontW, CreatePen, CreateSolidBrush, DeleteObject, EndPaint, FillRect,
    InvalidateRect, RoundRect, SelectObject, SetBkMode, SetTextColor, CLEARTYPE_QUALITY,
    CLIP_DEFAULT_PRECIS, DEFAULT_CHARSET, DEFAULT_PITCH, FF_SWISS, FW_NORMAL, FW_SEMIBOLD,
    HBRUSH, HDC, OUT_DEFAULT_PRECIS, PAINTSTRUCT, PS_SOLID, TRANSPARENT,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Controls::Dialogs::{ChooseColorW, CC_FULLOPEN, CC_RGBINIT, CHOOSECOLORW};
use windows::Win32::UI::Controls::{
    InitCommonControlsEx, ICC_BAR_CLASSES, ICC_STANDARD_CLASSES, INITCOMMONCONTROLSEX,
    TBM_SETPOS, TBM_SETRANGE,
};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    RegisterHotKey, UnregisterHotKey, HOT_KEY_MODIFIERS, MOD_ALT, MOD_CONTROL, MOD_NOREPEAT,
    MOD_SHIFT,
};
use windows::Win32::UI::WindowsAndMessaging::*;

const TBM_GETPOS: u32 = WM_USER;
const BST_CHECKED_VAL: usize = 1;
const TB_THUMBPOSITION: u32 = 4;
const TB_ENDTRACK: u32 = 8;

// Hotkey IDs
const HK_TOGGLE: i32 = 1;
const HK_BRIGHT_UP: i32 = 2;
const HK_BRIGHT_DN: i32 = 3;
const HK_PRESET_BASE: i32 = 100;

const PRESET_KEYS: &[(&str, u32)] = &[
    ("None", 0),
    ("1", 0x31), ("2", 0x32), ("3", 0x33), ("4", 0x34), ("5", 0x35),
    ("6", 0x36), ("7", 0x37), ("8", 0x38), ("9", 0x39), ("0", 0x30),
    ("F1", 0x70), ("F2", 0x71), ("F3", 0x72), ("F4", 0x73), ("F5", 0x74),
    ("F6", 0x75), ("F7", 0x76), ("F8", 0x77), ("F9", 0x78), ("F10", 0x79),
    ("F11", 0x7A), ("F12", 0x7B),
    ("Num 1", 0x61), ("Num 2", 0x62), ("Num 3", 0x63), ("Num 4", 0x64), ("Num 5", 0x65),
    ("Num 6", 0x66), ("Num 7", 0x67), ("Num 8", 0x68), ("Num 9", 0x69),
    ("A", 0x41), ("B", 0x42), ("C", 0x43), ("D", 0x44), ("E", 0x45), ("F", 0x46),
    ("G", 0x47), ("H", 0x48), ("I", 0x49), ("J", 0x4A), ("K", 0x4B), ("L", 0x4C),
    ("M", 0x4D), ("N", 0x4E), ("O", 0x4F), ("P", 0x50), ("Q", 0x51), ("R", 0x52),
    ("S", 0x53), ("T", 0x54), ("U", 0x55), ("V", 0x56), ("W", 0x57), ("X", 0x58),
    ("Y", 0x59), ("Z", 0x5A),
];

// Control IDs
const ID_BTN_POWER: isize = 100;
const ID_MODE_COMBO: isize = 101;
const ID_SLIDER_R: isize = 102;
const ID_SLIDER_G: isize = 103;
const ID_SLIDER_B: isize = 104;
const ID_BTN_PICKER: isize = 105;
const ID_SLIDER_BRIGHT: isize = 106;
const ID_SLIDER_SPEED: isize = 107;
const ID_CHK_IDLE: isize = 108;
const ID_SLIDER_IDLE_MIN: isize = 109;
const ID_SLIDER_IDLE_SEC: isize = 110;
const ID_COMBO_IDLE_MODE: isize = 111;
const ID_CHK_FADE_IN: isize = 112;
const ID_CHK_FADE_OUT: isize = 113;
const ID_CHK_STARTUP: isize = 114;
const ID_CHK_MINIMIZED: isize = 115;
const ID_CHK_WAKE: isize = 116;
const ID_BTN_REINIT: isize = 117;
const ID_LBL_STATUS: isize = 118;
const ID_LBL_RGB: isize = 119;
const ID_LBL_BRIGHT: isize = 120;
const ID_LBL_IDLE_VAL: isize = 121;

const ID_BTN_Q_ORANGE: isize = 130;
const ID_BTN_Q_CYAN: isize = 131;
const ID_BTN_Q_WHITE: isize = 132;
const ID_BTN_Q_RED: isize = 133;
const ID_BTN_Q_GREEN: isize = 134;
const ID_BTN_Q_PURPLE: isize = 135;

// Dynamic Presets Controls
const ID_COMBO_PRESETS: isize = 140;
const ID_EDIT_PRESET_NAME: isize = 141;
const ID_BTN_PRESET_LOAD: isize = 142;
const ID_BTN_PRESET_SAVE: isize = 143;
const ID_BTN_PRESET_ADD: isize = 144;
const ID_BTN_PRESET_DEL: isize = 145;
const ID_CHK_P_CTRL: isize = 146;
const ID_CHK_P_ALT: isize = 147;
const ID_CHK_P_SHIFT: isize = 148;
const ID_COMBO_P_KEY: isize = 149;
const ID_LBL_PRESET_INFO: isize = 150;

// Global Shortcuts & Glass UI Controls
const ID_CHK_HOTKEYS: isize = 151;
const ID_COMBO_HK_MOD: isize = 152;
const ID_COMBO_HK_TOGGLE: isize = 153;
const ID_CHK_GLASS: isize = 154;
const ID_SLIDER_OPACITY: isize = 155;
const ID_LBL_OPACITY: isize = 156;

static GUI_STATE: OnceLock<Arc<Mutex<AppState>>> = OnceLock::new();
static MAIN_HWND: OnceLock<isize> = OnceLock::new();
static UI_FONT: OnceLock<isize> = OnceLock::new();
static TITLE_FONT: OnceLock<isize> = OnceLock::new();
static CARD_BRUSH: OnceLock<isize> = OnceLock::new();
static BG_BRUSH: OnceLock<isize> = OnceLock::new();
static mut CUSTOM_COLORS: [COLORREF; 16] = [COLORREF(0); 16];

pub fn show_dashboard() {
    if let Some(&raw_hwnd) = MAIN_HWND.get() {
        unsafe {
            let hwnd = HWND(raw_hwnd as *mut _);
            SetTimer(hwnd, 1, 1000, None);
            let _ = ShowWindow(hwnd, SW_SHOW);
            let _ = SetForegroundWindow(hwnd);
            sync_controls_from_state(hwnd);
        }
    }
}

unsafe fn apply_glass_style(hwnd: HWND, opacity: u8, use_glass: bool) {
    // 1. Light Mode DWM agar titlebar putih bersih & teks hitam tajam
    let dark: i32 = 0;
    let _ = DwmSetWindowAttribute(
        hwnd,
        DWMWA_USE_IMMERSIVE_DARK_MODE,
        &dark as *const _ as *const _,
        std::mem::size_of::<i32>() as u32,
    );

    // 2. Sudut jendela membulat (Windows 11 DWMWCP_ROUND = 2)
    let corner: i32 = 2;
    let _ = DwmSetWindowAttribute(
        hwnd,
        DWMWINDOWATTRIBUTE(33),
        &corner as *const _ as *const _,
        std::mem::size_of::<i32>() as u32,
    );

    // 3. DWM System Backdrop (3 = Acrylic Frost Glass, 1 = None/Solid Putih)
    // Tanpa DwmExtendFrameIntoClientArea(-1) agar teks GDI tetap 100% solid hitam pekat!
    let backdrop: i32 = if use_glass { 3 } else { 1 };
    let _ = DwmSetWindowAttribute(
        hwnd,
        DWMWINDOWATTRIBUTE(38),
        &backdrop as *const _ as *const _,
        std::mem::size_of::<i32>() as u32,
    );

    // 4. Transparansi Glass (205..255) agar efek kaca tembus namun tulisan tetap hitam jelas
    let alpha = if use_glass { opacity.clamp(205, 252) } else { 255 };
    let _ = SetLayeredWindowAttributes(hwnd, COLORREF(0), alpha, LWA_ALPHA);

    let _ = InvalidateRect(hwnd, None, true);
}

pub fn run_main_window(state: Arc<Mutex<AppState>>) {
    let _ = GUI_STATE.set(state);

    unsafe {
        let icc = INITCOMMONCONTROLSEX {
            dwSize: std::mem::size_of::<INITCOMMONCONTROLSEX>() as u32,
            dwICC: ICC_BAR_CLASSES | ICC_STANDARD_CLASSES,
        };
        let _ = InitCommonControlsEx(&icc);

        let font = CreateFontW(
            -13,
            0,
            0,
            0,
            FW_NORMAL.0 as i32,
            0,
            0,
            0,
            DEFAULT_CHARSET.0 as u32,
            OUT_DEFAULT_PRECIS.0 as u32,
            CLIP_DEFAULT_PRECIS.0 as u32,
            CLEARTYPE_QUALITY.0 as u32,
            (DEFAULT_PITCH.0 | FF_SWISS.0) as u32,
            w!("Segoe UI"),
        );
        let _ = UI_FONT.set(font.0 as isize);

        let tfont = CreateFontW(
            -13,
            0,
            0,
            0,
            FW_SEMIBOLD.0 as i32,
            0,
            0,
            0,
            DEFAULT_CHARSET.0 as u32,
            OUT_DEFAULT_PRECIS.0 as u32,
            CLIP_DEFAULT_PRECIS.0 as u32,
            CLEARTYPE_QUALITY.0 as u32,
            (DEFAULT_PITCH.0 | FF_SWISS.0) as u32,
            w!("Segoe UI"),
        );
        let _ = TITLE_FONT.set(tfont.0 as isize);

        // Kartu putih bersih (#FFFFFF) di atas dasar kaca lembut (#EEF2F6)
        let card_br = CreateSolidBrush(COLORREF(0x00FFFFFF));
        let bg_br = CreateSolidBrush(COLORREF(0x00F6F2EE));
        let _ = CARD_BRUSH.set(card_br.0 as isize);
        let _ = BG_BRUSH.set(bg_br.0 as isize);

        let instance = GetModuleHandleW(None).unwrap();
        let class_name = w!("EvolP15LedDashboard");

        let wc = WNDCLASSW {
            lpfnWndProc: Some(window_proc),
            hInstance: instance.into(),
            lpszClassName: class_name,
            hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(),
            hbrBackground: bg_br,
            ..Default::default()
        };
        RegisterClassW(&wc);

        let hwnd = CreateWindowExW(
            WS_EX_LAYERED,
            class_name,
            w!("Colorful EVOL P15 LED Controller"),
            WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX | WS_CLIPCHILDREN,
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            712,
            668,
            None,
            None,
            instance,
            None,
        )
        .unwrap();

        let _ = MAIN_HWND.set(hwnd.0 as isize);

        let (opacity, glass, start_min) = {
            let st = GUI_STATE.get().unwrap().lock().unwrap();
            (st.config.ui_opacity, st.config.ui_mica_glass, st.config.start_minimized)
        };
        apply_glass_style(hwnd, opacity, glass);

        build_ui_controls(hwnd);
        rebuild_preset_combo(hwnd, 0);
        sync_controls_from_state(hwnd);
        refresh_hotkeys(hwnd);

        if !start_min {
            SetTimer(hwnd, 1, 1000, None);
            let _ = ShowWindow(hwnd, SW_SHOW);
        }

        let mut msg = MSG::default();
        while GetMessageW(&mut msg, None, 0, 0).into() {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }

        let _ = DeleteObject(card_br);
        let _ = DeleteObject(bg_br);
    }
}

unsafe fn refresh_hotkeys(hwnd: HWND) {
    for id in [HK_TOGGLE, HK_BRIGHT_UP, HK_BRIGHT_DN] {
        let _ = UnregisterHotKey(hwnd, id);
    }
    for i in 0..50 {
        let _ = UnregisterHotKey(hwnd, HK_PRESET_BASE + i);
    }

    let (hk, presets) = {
        let st = GUI_STATE.get().unwrap().lock().unwrap();
        (st.config.hotkeys.clone(), st.config.presets.clone())
    };

    if !hk.enabled {
        return;
    }

    let mods: HOT_KEY_MODIFIERS = match hk.mod_index {
        1 => MOD_CONTROL | MOD_SHIFT | MOD_NOREPEAT,
        2 => MOD_ALT | MOD_SHIFT | MOD_NOREPEAT,
        _ => MOD_CONTROL | MOD_ALT | MOD_NOREPEAT,
    };

    let k_toggle: u32 = match hk.toggle_key_index {
        1 => 0x4C,
        2 => 0x73,
        _ => 0x30,
    };

    let _ = RegisterHotKey(hwnd, HK_TOGGLE, mods, k_toggle);
    let _ = RegisterHotKey(hwnd, HK_BRIGHT_UP, mods, 0x26);
    let _ = RegisterHotKey(hwnd, HK_BRIGHT_DN, mods, 0x28);

    for (idx, p) in presets.iter().enumerate().take(50) {
        if p.hotkey_vk != 0 {
            let p_mods = HOT_KEY_MODIFIERS(p.hotkey_mods) | MOD_NOREPEAT;
            let _ = RegisterHotKey(hwnd, HK_PRESET_BASE + idx as i32, p_mods, p.hotkey_vk);
        }
    }
}

unsafe fn add_ctrl(
    parent: HWND,
    class: &str,
    text: &str,
    style: u32,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    id: isize,
    bold: bool,
) -> HWND {
    let hwnd = CreateWindowExW(
        WINDOW_EX_STYLE::default(),
        &HSTRING::from(class),
        &HSTRING::from(text),
        WINDOW_STYLE(WS_CHILD.0 | WS_VISIBLE.0 | style),
        x,
        y,
        w,
        h,
        parent,
        HMENU(id as *mut _),
        None,
        None,
    )
    .unwrap();
    let font_opt = if bold { TITLE_FONT.get() } else { UI_FONT.get() };
    if let Some(&f) = font_opt {
        SendMessageW(hwnd, WM_SETFONT, WPARAM(f as usize), LPARAM(1));
    }
    hwnd
}

unsafe fn build_ui_controls(hwnd: HWND) {
    // --- KARTU 1 (KIRI ATAS): KEYBOARD LIGHTING CONTROL ---
    add_ctrl(hwnd, "STATIC", "Keyboard Lighting Control", 0, 30, 18, 295, 20, 0, true);

    add_ctrl(hwnd, "BUTTON", "LED Power: ON", 0, 30, 42, 295, 28, ID_BTN_POWER, false);

    add_ctrl(hwnd, "STATIC", "Lighting Mode:", 0, 30, 80, 100, 20, 0, false);
    let combo = add_ctrl(hwnd, "COMBOBOX", "", (CBS_DROPDOWNLIST as u32) | WS_VSCROLL.0, 130, 76, 195, 160, ID_MODE_COMBO, false);
    for mode_name in ["Static Color", "Breathing", "Color Cycle", "Wave", "Off"] {
        SendMessageW(combo, CB_ADDSTRING, WPARAM(0), LPARAM(HSTRING::from(mode_name).as_ptr() as isize));
    }

    add_ctrl(hwnd, "STATIC", "RGB: (255, 85, 0)  Hex: #FF5500", 0, 30, 108, 295, 20, ID_LBL_RGB, false);
    let sr = add_ctrl(hwnd, "msctls_trackbar32", "", 0, 30, 128, 295, 24, ID_SLIDER_R, false);
    let sg = add_ctrl(hwnd, "msctls_trackbar32", "", 0, 30, 154, 295, 24, ID_SLIDER_G, false);
    let sb = add_ctrl(hwnd, "msctls_trackbar32", "", 0, 30, 180, 295, 24, ID_SLIDER_B, false);
    for s in [sr, sg, sb] {
        SendMessageW(s, TBM_SETRANGE, WPARAM(1), LPARAM((255 << 16) | 0));
    }

    add_ctrl(hwnd, "BUTTON", "Pilih Warna Kustom (Color Picker)...", 0, 30, 210, 295, 26, ID_BTN_PICKER, false);

    add_ctrl(hwnd, "BUTTON", "Orange", 0, 30, 242, 94, 24, ID_BTN_Q_ORANGE, false);
    add_ctrl(hwnd, "BUTTON", "Cyan", 0, 130, 242, 94, 24, ID_BTN_Q_CYAN, false);
    add_ctrl(hwnd, "BUTTON", "White", 0, 230, 242, 95, 24, ID_BTN_Q_WHITE, false);
    add_ctrl(hwnd, "BUTTON", "Red", 0, 30, 270, 94, 24, ID_BTN_Q_RED, false);
    add_ctrl(hwnd, "BUTTON", "Green", 0, 130, 270, 94, 24, ID_BTN_Q_GREEN, false);
    add_ctrl(hwnd, "BUTTON", "Purple", 0, 230, 270, 95, 24, ID_BTN_Q_PURPLE, false);

    add_ctrl(hwnd, "STATIC", "Brightness: 80%", 0, 30, 302, 295, 18, ID_LBL_BRIGHT, false);
    let sbr = add_ctrl(hwnd, "msctls_trackbar32", "", 0, 30, 322, 295, 24, ID_SLIDER_BRIGHT, false);
    SendMessageW(sbr, TBM_SETRANGE, WPARAM(1), LPARAM((255 << 16) | 0));

    add_ctrl(hwnd, "STATIC", "Effect Speed (1 - 10):", 0, 30, 352, 295, 18, 0, false);
    let ssp = add_ctrl(hwnd, "msctls_trackbar32", "", 0, 30, 372, 295, 24, ID_SLIDER_SPEED, false);
    SendMessageW(ssp, TBM_SETRANGE, WPARAM(1), LPARAM((10 << 16) | 1));

    // --- KARTU 2 (KIRI BAWAH): DYNAMIC CUSTOM PRESETS & SHORTCUTS ---
    add_ctrl(hwnd, "STATIC", "Custom Presets && Shortcut Kustom", 0, 30, 420, 295, 20, 0, true);

    add_ctrl(hwnd, "COMBOBOX", "", (CBS_DROPDOWNLIST as u32) | WS_VSCROLL.0, 30, 444, 190, 180, ID_COMBO_PRESETS, false);
    add_ctrl(hwnd, "BUTTON", "Muat", 0, 226, 443, 99, 24, ID_BTN_PRESET_LOAD, false);

    add_ctrl(hwnd, "STATIC", "Nama:", 0, 30, 476, 42, 20, 0, false);
    add_ctrl(hwnd, "EDIT", "", WS_BORDER.0 | (ES_AUTOHSCROLL as u32), 76, 473, 249, 22, ID_EDIT_PRESET_NAME, false);

    add_ctrl(hwnd, "STATIC", "Shortcut:", 0, 30, 504, 52, 20, 0, false);
    add_ctrl(hwnd, "BUTTON", "Ctrl", BS_AUTOCHECKBOX as u32, 84, 502, 45, 22, ID_CHK_P_CTRL, false);
    add_ctrl(hwnd, "BUTTON", "Alt", BS_AUTOCHECKBOX as u32, 130, 502, 42, 22, ID_CHK_P_ALT, false);
    add_ctrl(hwnd, "BUTTON", "Shift", BS_AUTOCHECKBOX as u32, 174, 502, 48, 22, ID_CHK_P_SHIFT, false);
    let cpkey = add_ctrl(hwnd, "COMBOBOX", "", (CBS_DROPDOWNLIST as u32) | WS_VSCROLL.0, 226, 501, 99, 200, ID_COMBO_P_KEY, false);
    for (label, _) in PRESET_KEYS {
        SendMessageW(cpkey, CB_ADDSTRING, WPARAM(0), LPARAM(HSTRING::from(*label).as_ptr() as isize));
    }

    add_ctrl(hwnd, "BUTTON", "Simpan / Update", 0, 30, 534, 110, 26, ID_BTN_PRESET_SAVE, false);
    add_ctrl(hwnd, "BUTTON", "+ Tambah Baru", 0, 146, 534, 98, 26, ID_BTN_PRESET_ADD, false);
    add_ctrl(hwnd, "BUTTON", "Hapus", 0, 250, 534, 75, 26, ID_BTN_PRESET_DEL, false);

    add_ctrl(hwnd, "STATIC", "Pilih preset atau buat baru dengan shortcut bebas.", 0, 30, 566, 295, 20, ID_LBL_PRESET_INFO, false);

    // --- KARTU 3 (KANAN ATAS): POWER, IDLE & FADE ---
    add_ctrl(hwnd, "STATIC", "Power, Idle Timeout && Transitions", 0, 370, 18, 295, 20, 0, true);
    add_ctrl(hwnd, "BUTTON", "Enable auto turn-off when idle", BS_AUTOCHECKBOX as u32, 370, 42, 295, 22, ID_CHK_IDLE, false);

    add_ctrl(hwnd, "STATIC", "Deteksi:", 0, 370, 70, 55, 20, 0, false);
    let cidle = add_ctrl(hwnd, "COMBOBOX", "", (CBS_DROPDOWNLIST as u32) | WS_VSCROLL.0, 428, 66, 237, 100, ID_COMBO_IDLE_MODE, false);
    for s in ["Semua Interaksi (Keyboard + Mouse)", "Hanya Keyboard (Mouse Diabaikan)"] {
        SendMessageW(cidle, CB_ADDSTRING, WPARAM(0), LPARAM(HSTRING::from(s).as_ptr() as isize));
    }

    add_ctrl(hwnd, "STATIC", "Idle Timeout: 5 menit 0 detik", 0, 370, 96, 295, 18, ID_LBL_IDLE_VAL, false);
    add_ctrl(hwnd, "STATIC", "Menit (0-60):", 0, 370, 118, 80, 20, 0, false);
    let smin = add_ctrl(hwnd, "msctls_trackbar32", "", 0, 450, 114, 215, 24, ID_SLIDER_IDLE_MIN, false);
    SendMessageW(smin, TBM_SETRANGE, WPARAM(1), LPARAM((60 << 16) | 0));

    add_ctrl(hwnd, "STATIC", "Detik (0-59):", 0, 370, 144, 80, 20, 0, false);
    let ssec = add_ctrl(hwnd, "msctls_trackbar32", "", 0, 450, 140, 215, 24, ID_SLIDER_IDLE_SEC, false);
    SendMessageW(ssec, TBM_SETRANGE, WPARAM(1), LPARAM((59 << 16) | 0));

    add_ctrl(hwnd, "BUTTON", "Smooth Fade-In (Startup / Wake / On)", BS_AUTOCHECKBOX as u32, 370, 170, 295, 22, ID_CHK_FADE_IN, false);
    add_ctrl(hwnd, "BUTTON", "Smooth Fade-Out (Idle / Off)", BS_AUTOCHECKBOX as u32, 370, 194, 295, 22, ID_CHK_FADE_OUT, false);
    add_ctrl(hwnd, "STATIC", "Idle: 0s / 300s (Active)", 0, 370, 220, 295, 32, ID_LBL_STATUS, false);

    // --- KARTU 4 (KANAN TENGAH): GLOBAL SHORTCUTS & GLASS UI ---
    add_ctrl(hwnd, "STATIC", "Global Hotkeys && Glass UI Appearance", 0, 370, 272, 295, 20, 0, true);
    add_ctrl(hwnd, "BUTTON", "Aktifkan Semua Global Shortcuts", BS_AUTOCHECKBOX as u32, 370, 296, 295, 22, ID_CHK_HOTKEYS, false);

    add_ctrl(hwnd, "STATIC", "Mod:", 0, 370, 324, 35, 20, 0, false);
    let cmod = add_ctrl(hwnd, "COMBOBOX", "", (CBS_DROPDOWNLIST as u32) | WS_VSCROLL.0, 408, 320, 105, 120, ID_COMBO_HK_MOD, false);
    for s in ["Ctrl + Alt", "Ctrl + Shift", "Alt + Shift"] {
        SendMessageW(cmod, CB_ADDSTRING, WPARAM(0), LPARAM(HSTRING::from(s).as_ptr() as isize));
    }

    add_ctrl(hwnd, "STATIC", "Toggle:", 0, 520, 324, 48, 20, 0, false);
    let ctog = add_ctrl(hwnd, "COMBOBOX", "", (CBS_DROPDOWNLIST as u32) | WS_VSCROLL.0, 570, 320, 95, 120, ID_COMBO_HK_TOGGLE, false);
    for s in ["0", "L", "F4"] {
        SendMessageW(ctog, CB_ADDSTRING, WPARAM(0), LPARAM(HSTRING::from(s).as_ptr() as isize));
    }

    add_ctrl(hwnd, "BUTTON", "Glass UI Effect (Matikan untuk putih solid)", BS_AUTOCHECKBOX as u32, 370, 352, 295, 22, ID_CHK_GLASS, false);
    add_ctrl(hwnd, "STATIC", "Transparansi Glass: 92%", 0, 370, 380, 295, 18, ID_LBL_OPACITY, false);
    let sop = add_ctrl(hwnd, "msctls_trackbar32", "", 0, 370, 400, 295, 24, ID_SLIDER_OPACITY, false);
    SendMessageW(sop, TBM_SETRANGE, WPARAM(1), LPARAM((252 << 16) | 205));

    // --- KARTU 5 (KANAN BAWAH): STARTUP & SYSTEM INTEGRATION ---
    add_ctrl(hwnd, "STATIC", "Startup && System Integration", 0, 370, 454, 295, 20, 0, true);
    add_ctrl(hwnd, "BUTTON", "Run automatically on Windows startup", BS_AUTOCHECKBOX as u32, 370, 478, 295, 22, ID_CHK_STARTUP, false);
    add_ctrl(hwnd, "BUTTON", "Start minimized to System Tray (Silent)", BS_AUTOCHECKBOX as u32, 370, 502, 295, 22, ID_CHK_MINIMIZED, false);
    add_ctrl(hwnd, "BUTTON", "Re-apply profile on wake from Sleep", BS_AUTOCHECKBOX as u32, 370, 526, 295, 22, ID_CHK_WAKE, false);
    add_ctrl(hwnd, "BUTTON", "Paksa Refresh LED (Fix Sleep Bug)", 0, 370, 554, 295, 28, ID_BTN_REINIT, false);

    // --- FOOTER ---
    add_ctrl(
        hwnd,
        "STATIC",
        "Bridge: InsydeDCHU.dll (Native Clevo EC) • Auto-Save • Tutup (X) untuk sembunyi ke System Tray",
        0,
        18,
        604,
        665,
        20,
        0,
        false,
    );
}

unsafe fn rebuild_preset_combo(hwnd: HWND, select_idx: usize) {
    let combo = GetDlgItem(hwnd, ID_COMBO_PRESETS as i32).unwrap();
    SendMessageW(combo, CB_RESETCONTENT, WPARAM(0), LPARAM(0));

    let presets = {
        let st = GUI_STATE.get().unwrap().lock().unwrap();
        st.config.presets.clone()
    };

    for (i, p) in presets.iter().enumerate() {
        let label = format!("{}. {}", i + 1, p.name);
        SendMessageW(combo, CB_ADDSTRING, WPARAM(0), LPARAM(HSTRING::from(label).as_ptr() as isize));
    }

    if !presets.is_empty() {
        let idx = select_idx.min(presets.len() - 1);
        SendMessageW(combo, CB_SETCURSEL, WPARAM(idx), LPARAM(0));
        sync_preset_editor_fields(hwnd, idx);
    }
}

unsafe fn sync_preset_editor_fields(hwnd: HWND, idx: usize) {
    let p_opt = {
        let st = GUI_STATE.get().unwrap().lock().unwrap();
        st.config.presets.get(idx).cloned()
    };

    if let Some(p) = p_opt {
        let _ = SetWindowTextW(GetDlgItem(hwnd, ID_EDIT_PRESET_NAME as i32).unwrap(), &HSTRING::from(p.name));
        let set_chk = |id: isize, on: bool| {
            SendMessageW(GetDlgItem(hwnd, id as i32).unwrap(), BM_SETCHECK, WPARAM(if on { BST_CHECKED_VAL } else { 0 }), LPARAM(0));
        };
        set_chk(ID_CHK_P_ALT, (p.hotkey_mods & MOD_ALT.0) != 0);
        set_chk(ID_CHK_P_CTRL, (p.hotkey_mods & MOD_CONTROL.0) != 0);
        set_chk(ID_CHK_P_SHIFT, (p.hotkey_mods & MOD_SHIFT.0) != 0);

        let key_idx = PRESET_KEYS.iter().position(|(_, vk)| *vk == p.hotkey_vk).unwrap_or(0);
        SendMessageW(GetDlgItem(hwnd, ID_COMBO_P_KEY as i32).unwrap(), CB_SETCURSEL, WPARAM(key_idx), LPARAM(0));
    }
}

unsafe fn get_edit_text(hwnd: HWND, id: isize) -> String {
    let ctrl = GetDlgItem(hwnd, id as i32).unwrap();
    let mut buf = [0u16; 128];
    let len = GetWindowTextW(ctrl, &mut buf) as usize;
    String::from_utf16_lossy(&buf[..len]).trim().to_string()
}

unsafe fn sync_controls_from_state(hwnd: HWND) {
    let st = GUI_STATE.get().unwrap().lock().unwrap();
    let cfg = &st.config;

    let pwr_txt = if cfg.enabled {
        "LED Power: ON (Klik untuk Matikan)"
    } else {
        "LED Power: OFF (Klik untuk Nyalakan)"
    };
    let _ = SetWindowTextW(GetDlgItem(hwnd, ID_BTN_POWER as i32).unwrap(), &HSTRING::from(pwr_txt));

    SendMessageW(GetDlgItem(hwnd, ID_MODE_COMBO as i32).unwrap(), CB_SETCURSEL, WPARAM(cfg.mode as usize), LPARAM(0));
    SendMessageW(GetDlgItem(hwnd, ID_COMBO_IDLE_MODE as i32).unwrap(), CB_SETCURSEL, WPARAM(cfg.idle_detect_mode as usize), LPARAM(0));
    SendMessageW(GetDlgItem(hwnd, ID_SLIDER_R as i32).unwrap(), TBM_SETPOS, WPARAM(1), LPARAM(cfg.r as isize));
    SendMessageW(GetDlgItem(hwnd, ID_SLIDER_G as i32).unwrap(), TBM_SETPOS, WPARAM(1), LPARAM(cfg.g as isize));
    SendMessageW(GetDlgItem(hwnd, ID_SLIDER_B as i32).unwrap(), TBM_SETPOS, WPARAM(1), LPARAM(cfg.b as isize));
    SendMessageW(GetDlgItem(hwnd, ID_SLIDER_BRIGHT as i32).unwrap(), TBM_SETPOS, WPARAM(1), LPARAM(cfg.brightness as isize));
    SendMessageW(GetDlgItem(hwnd, ID_SLIDER_SPEED as i32).unwrap(), TBM_SETPOS, WPARAM(1), LPARAM(cfg.effect_speed as isize));
    SendMessageW(GetDlgItem(hwnd, ID_SLIDER_OPACITY as i32).unwrap(), TBM_SETPOS, WPARAM(1), LPARAM(cfg.ui_opacity.clamp(205, 252) as isize));

    let mins = cfg.idle_timeout_secs / 60;
    let secs = cfg.idle_timeout_secs % 60;
    SendMessageW(GetDlgItem(hwnd, ID_SLIDER_IDLE_MIN as i32).unwrap(), TBM_SETPOS, WPARAM(1), LPARAM(mins as isize));
    SendMessageW(GetDlgItem(hwnd, ID_SLIDER_IDLE_SEC as i32).unwrap(), TBM_SETPOS, WPARAM(1), LPARAM(secs as isize));

    SendMessageW(GetDlgItem(hwnd, ID_COMBO_HK_MOD as i32).unwrap(), CB_SETCURSEL, WPARAM(cfg.hotkeys.mod_index), LPARAM(0));
    SendMessageW(GetDlgItem(hwnd, ID_COMBO_HK_TOGGLE as i32).unwrap(), CB_SETCURSEL, WPARAM(cfg.hotkeys.toggle_key_index), LPARAM(0));

    let chk = |id: isize, val: bool| {
        SendMessageW(
            GetDlgItem(hwnd, id as i32).unwrap(),
            BM_SETCHECK,
            WPARAM(if val { BST_CHECKED_VAL } else { 0 }),
            LPARAM(0),
        );
    };
    chk(ID_CHK_IDLE, cfg.idle_enabled);
    chk(ID_CHK_FADE_IN, cfg.fade_in);
    chk(ID_CHK_FADE_OUT, cfg.fade_out);
    chk(ID_CHK_HOTKEYS, cfg.hotkeys.enabled);
    chk(ID_CHK_GLASS, cfg.ui_mica_glass);
    chk(ID_CHK_STARTUP, cfg.run_on_startup);
    chk(ID_CHK_MINIMIZED, cfg.start_minimized);
    chk(ID_CHK_WAKE, cfg.reapply_on_wake);

    update_labels(hwnd, cfg.r, cfg.g, cfg.b, cfg.brightness, mins, secs, cfg.ui_opacity);
}

unsafe fn update_labels(hwnd: HWND, r: u8, g: u8, b: u8, bright: u8, idle_mins: u64, idle_secs: u64, opacity: u8) {
    let rgb_txt = HSTRING::from(format!("RGB: ({}, {}, {})  Hex: #{:02X}{:02X}{:02X}", r, g, b, r, g, b));
    let _ = SetWindowTextW(GetDlgItem(hwnd, ID_LBL_RGB as i32).unwrap(), &rgb_txt);

    let pct = (bright as u32 * 100) / 255;
    let _ = SetWindowTextW(GetDlgItem(hwnd, ID_LBL_BRIGHT as i32).unwrap(), &HSTRING::from(format!("Brightness: {}%", pct)));

    let id_txt = HSTRING::from(format!("Idle Timeout: {} menit {} detik", idle_mins, idle_secs));
    let _ = SetWindowTextW(GetDlgItem(hwnd, ID_LBL_IDLE_VAL as i32).unwrap(), &id_txt);

    let op_pct = (opacity.clamp(205, 252) as u32 * 100) / 255;
    let _ = SetWindowTextW(GetDlgItem(hwnd, ID_LBL_OPACITY as i32).unwrap(), &HSTRING::from(format!("Transparansi Glass: {}%", op_pct)));
}

unsafe fn draw_glass_cards(hdc: HDC) {
    let card_br = HBRUSH(*CARD_BRUSH.get().unwrap() as *mut _);
    let border_pen = CreatePen(PS_SOLID, 1, COLORREF(0x00E0DCD8));
    let old_pen = SelectObject(hdc, border_pen);
    let old_br = SelectObject(hdc, card_br);

    let cards = [
        (16, 10, 341, 404),   // Kartu 1: Keyboard Lighting
        (16, 412, 341, 594),  // Kartu 2: Custom Presets
        (355, 10, 680, 260),  // Kartu 3: Power & Idle
        (355, 264, 680, 442), // Kartu 4: Hotkeys & Glass
        (355, 446, 680, 594), // Kartu 5: Startup & System
    ];

    for (l, t, r, b) in cards {
        let _ = RoundRect(hdc, l, t, r, b, 12, 12);
    }

    SelectObject(hdc, old_br);
    SelectObject(hdc, old_pen);
    let _ = DeleteObject(border_pen);
}

unsafe extern "system" fn window_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match msg {
        WM_ERASEBKGND => {
            let hdc = HDC(wparam.0 as *mut _);
            let mut rc = RECT::default();
            let _ = GetClientRect(hwnd, &mut rc);
            let bg_br = HBRUSH(*BG_BRUSH.get().unwrap() as *mut _);
            FillRect(hdc, &rc, bg_br);
            draw_glass_cards(hdc);
            return LRESULT(1);
        }
        WM_PAINT => {
            let mut ps = PAINTSTRUCT::default();
            let hdc = BeginPaint(hwnd, &mut ps);
            draw_glass_cards(hdc);
            let _ = EndPaint(hwnd, &ps);
            return LRESULT(0);
        }
        WM_CTLCOLORSTATIC | WM_CTLCOLORBTN => {
            let hdc = HDC(wparam.0 as *mut _);
            let ctrl_hwnd = HWND(lparam.0 as *mut _);
            let mut rc = RECT::default();
            let _ = GetWindowRect(ctrl_hwnd, &mut rc);
            let mut pt = windows::Win32::Foundation::POINT { x: rc.left, y: rc.top };
            let _ = windows::Win32::Graphics::Gdi::ScreenToClient(hwnd, &mut pt);

            SetBkMode(hdc, TRANSPARENT);
            SetTextColor(hdc, COLORREF(0x00141414));

            if pt.y > 596 {
                return LRESULT(*BG_BRUSH.get().unwrap());
            }
            return LRESULT(*CARD_BRUSH.get().unwrap());
        }
        WM_CLOSE => {
            let _ = KillTimer(hwnd, 1);
            let _ = ShowWindow(hwnd, SW_HIDE);
            return LRESULT(0);
        }
        WM_DESTROY => {
            let _ = KillTimer(hwnd, 1);
            for id in [HK_TOGGLE, HK_BRIGHT_UP, HK_BRIGHT_DN] {
                let _ = UnregisterHotKey(hwnd, id);
            }
            for i in 0..50 {
                let _ = UnregisterHotKey(hwnd, HK_PRESET_BASE + i);
            }
            PostQuitMessage(0);
        }
        WM_HOTKEY => {
            if let Some(state_arc) = GUI_STATE.get() {
                let hk_id = wparam.0 as i32;
                {
                    let mut st = state_arc.lock().unwrap();
                    if hk_id >= HK_PRESET_BASE {
                        crate::apply_preset_slot(&mut st, (hk_id - HK_PRESET_BASE) as usize);
                    } else {
                        match hk_id {
                            HK_TOGGLE => crate::toggle_led(&mut st),
                            HK_BRIGHT_UP => {
                                st.config.brightness = st.config.brightness.saturating_add(25);
                                st.config.enabled = true;
                                st.is_idle_off = false;
                                st.controller.set_brightness(st.config.brightness);
                                st.config.save();
                            }
                            HK_BRIGHT_DN => {
                                st.config.brightness = st.config.brightness.saturating_sub(25);
                                st.is_idle_off = false;
                                st.controller.set_brightness(st.config.brightness);
                                st.config.save();
                            }
                            _ => {}
                        }
                    }
                }
                if IsWindowVisible(hwnd).as_bool() {
                    sync_controls_from_state(hwnd);
                }
            }
        }
        WM_TIMER => {
            if let Some(state_arc) = GUI_STATE.get() {
                let st = state_arc.lock().unwrap();
                let kb_only = st.config.idle_detect_mode == IdleDetectMode::KeyboardOnly;
                let idle_secs = crate::idle::get_idle_seconds(kb_only);
                let mode_lbl = if kb_only { "Keyboard" } else { "Semua Input" };
                let status = if !st.config.enabled {
                    "Status: LED Dimatikan Manual".to_string()
                } else if !st.config.idle_enabled {
                    "Idle Timer: Nonaktif (LED Selalu Nyala)".to_string()
                } else if st.is_idle_off {
                    format!("Status: LED Off (Idle - {})\nWaktu Idle: {}s / {}s", mode_lbl, idle_secs, st.config.idle_timeout_secs)
                } else {
                    format!("Status: Active (Deteksi: {})\nWaktu Idle: {}s / {}s", mode_lbl, idle_secs, st.config.idle_timeout_secs)
                };
                if let Ok(lbl) = GetDlgItem(hwnd, ID_LBL_STATUS as i32) {
                    let _ = SetWindowTextW(lbl, &HSTRING::from(status));
                }
            }
        }
        WM_HSCROLL => {
            if let Some(state_arc) = GUI_STATE.get() {
                let r = SendMessageW(GetDlgItem(hwnd, ID_SLIDER_R as i32).unwrap(), TBM_GETPOS, WPARAM(0), LPARAM(0)).0 as u8;
                let g = SendMessageW(GetDlgItem(hwnd, ID_SLIDER_G as i32).unwrap(), TBM_GETPOS, WPARAM(0), LPARAM(0)).0 as u8;
                let b = SendMessageW(GetDlgItem(hwnd, ID_SLIDER_B as i32).unwrap(), TBM_GETPOS, WPARAM(0), LPARAM(0)).0 as u8;
                let br = SendMessageW(GetDlgItem(hwnd, ID_SLIDER_BRIGHT as i32).unwrap(), TBM_GETPOS, WPARAM(0), LPARAM(0)).0 as u8;
                let sp = SendMessageW(GetDlgItem(hwnd, ID_SLIDER_SPEED as i32).unwrap(), TBM_GETPOS, WPARAM(0), LPARAM(0)).0 as u8;
                let mins = SendMessageW(GetDlgItem(hwnd, ID_SLIDER_IDLE_MIN as i32).unwrap(), TBM_GETPOS, WPARAM(0), LPARAM(0)).0 as u64;
                let secs = SendMessageW(GetDlgItem(hwnd, ID_SLIDER_IDLE_SEC as i32).unwrap(), TBM_GETPOS, WPARAM(0), LPARAM(0)).0 as u64;
                let opacity = SendMessageW(GetDlgItem(hwnd, ID_SLIDER_OPACITY as i32).unwrap(), TBM_GETPOS, WPARAM(0), LPARAM(0)).0 as u8;

                let total_idle = (mins * 60 + secs).max(5);
                let scroll_code = (wparam.0 & 0xFFFF) as u32;

                let glass = {
                    let mut st = state_arc.lock().unwrap();
                    st.config.r = r;
                    st.config.g = g;
                    st.config.b = b;
                    st.config.brightness = br;
                    st.config.effect_speed = sp;
                    st.config.idle_timeout_secs = total_idle;
                    st.config.ui_opacity = opacity;
                    st.config.enabled = true;
                    st.is_idle_off = false;
                    st.controller.set_color(r, g, b);
                    st.controller.set_brightness(br);

                    if scroll_code == TB_ENDTRACK || scroll_code == TB_THUMBPOSITION {
                        st.config.save();
                    }
                    st.config.ui_mica_glass
                };

                apply_glass_style(hwnd, opacity, glass);
                update_labels(hwnd, r, g, b, br, total_idle / 60, total_idle % 60, opacity);
            }
        }
        WM_COMMAND => {
            let id = (wparam.0 & 0xFFFF) as isize;
            let code = ((wparam.0 >> 16) & 0xFFFF) as u32;

            if let Some(state_arc) = GUI_STATE.get() {
                match id {
                    ID_BTN_POWER => {
                        {
                            let mut st = state_arc.lock().unwrap();
                            crate::toggle_led(&mut st);
                        }
                        sync_controls_from_state(hwnd);
                    }
                    ID_MODE_COMBO if code == CBN_SELCHANGE => {
                        let idx = SendMessageW(GetDlgItem(hwnd, ID_MODE_COMBO as i32).unwrap(), CB_GETCURSEL, WPARAM(0), LPARAM(0)).0 as usize;
                        {
                            let mut st = state_arc.lock().unwrap();
                            st.config.mode = LedMode::from_index(idx);
                            if st.config.mode == LedMode::Off {
                                st.config.enabled = false;
                                if st.config.fade_out {
                                    st.controller.fade_out(st.config.brightness);
                                } else {
                                    st.controller.set_brightness(0);
                                }
                            } else {
                                st.config.enabled = true;
                                st.controller.set_color(st.config.r, st.config.g, st.config.b);
                                st.controller.set_brightness(st.config.brightness);
                            }
                            st.config.save();
                        }
                        sync_controls_from_state(hwnd);
                    }
                    ID_COMBO_IDLE_MODE if code == CBN_SELCHANGE => {
                        let idx = SendMessageW(GetDlgItem(hwnd, ID_COMBO_IDLE_MODE as i32).unwrap(), CB_GETCURSEL, WPARAM(0), LPARAM(0)).0 as usize;
                        let mut st = state_arc.lock().unwrap();
                        st.config.idle_detect_mode = IdleDetectMode::from_index(idx);
                        st.config.save();
                    }
                    ID_COMBO_PRESETS if code == CBN_SELCHANGE => {
                        let idx = SendMessageW(GetDlgItem(hwnd, ID_COMBO_PRESETS as i32).unwrap(), CB_GETCURSEL, WPARAM(0), LPARAM(0)).0 as usize;
                        sync_preset_editor_fields(hwnd, idx);
                    }
                    ID_BTN_PRESET_LOAD => {
                        let idx = SendMessageW(GetDlgItem(hwnd, ID_COMBO_PRESETS as i32).unwrap(), CB_GETCURSEL, WPARAM(0), LPARAM(0)).0 as usize;
                        {
                            let mut st = state_arc.lock().unwrap();
                            crate::apply_preset_slot(&mut st, idx);
                        }
                        sync_controls_from_state(hwnd);
                        let _ = SetWindowTextW(GetDlgItem(hwnd, ID_LBL_PRESET_INFO as i32).unwrap(), &HSTRING::from("Preset berhasil diterapkan!"));
                    }
                    ID_BTN_PRESET_SAVE | ID_BTN_PRESET_ADD => {
                        let name = get_edit_text(hwnd, ID_EDIT_PRESET_NAME);
                        let final_name = if name.is_empty() { "Custom Preset".to_string() } else { name };

                        let mut p_mods = 0u32;
                        if SendMessageW(GetDlgItem(hwnd, ID_CHK_P_ALT as i32).unwrap(), BM_GETCHECK, WPARAM(0), LPARAM(0)).0 == BST_CHECKED_VAL as isize {
                            p_mods |= MOD_ALT.0;
                        }
                        if SendMessageW(GetDlgItem(hwnd, ID_CHK_P_CTRL as i32).unwrap(), BM_GETCHECK, WPARAM(0), LPARAM(0)).0 == BST_CHECKED_VAL as isize {
                            p_mods |= MOD_CONTROL.0;
                        }
                        if SendMessageW(GetDlgItem(hwnd, ID_CHK_P_SHIFT as i32).unwrap(), BM_GETCHECK, WPARAM(0), LPARAM(0)).0 == BST_CHECKED_VAL as isize {
                            p_mods |= MOD_SHIFT.0;
                        }
                        let k_idx = SendMessageW(GetDlgItem(hwnd, ID_COMBO_P_KEY as i32).unwrap(), CB_GETCURSEL, WPARAM(0), LPARAM(0)).0 as usize;
                        let p_vk = PRESET_KEYS.get(k_idx).map(|(_, vk)| *vk).unwrap_or(0);

                        let target_idx = {
                            let mut st = state_arc.lock().unwrap();
                            let new_preset = Preset {
                                name: final_name,
                                mode: st.config.mode,
                                r: st.config.r,
                                g: st.config.g,
                                b: st.config.b,
                                brightness: st.config.brightness,
                                effect_speed: st.config.effect_speed,
                                hotkey_mods: p_mods,
                                hotkey_vk: p_vk,
                            };

                            if id == ID_BTN_PRESET_ADD {
                                st.config.presets.push(new_preset);
                                st.config.save();
                                st.config.presets.len() - 1
                            } else {
                                let cur = SendMessageW(GetDlgItem(hwnd, ID_COMBO_PRESETS as i32).unwrap(), CB_GETCURSEL, WPARAM(0), LPARAM(0)).0 as usize;
                                if let Some(slot) = st.config.presets.get_mut(cur) {
                                    *slot = new_preset;
                                }
                                st.config.save();
                                cur
                            }
                        };

                        rebuild_preset_combo(hwnd, target_idx);
                        refresh_hotkeys(hwnd);
                        let msg_txt = if id == ID_BTN_PRESET_ADD { "Preset baru ditambahkan!" } else { "Preset & shortcut diperbarui!" };
                        let _ = SetWindowTextW(GetDlgItem(hwnd, ID_LBL_PRESET_INFO as i32).unwrap(), &HSTRING::from(msg_txt));
                    }
                    ID_BTN_PRESET_DEL => {
                        let cur = SendMessageW(GetDlgItem(hwnd, ID_COMBO_PRESETS as i32).unwrap(), CB_GETCURSEL, WPARAM(0), LPARAM(0)).0 as usize;
                        let deleted = {
                            let mut st = state_arc.lock().unwrap();
                            if st.config.presets.len() > 1 && cur < st.config.presets.len() {
                                st.config.presets.remove(cur);
                                st.config.save();
                                true
                            } else {
                                false
                            }
                        };
                        if deleted {
                            rebuild_preset_combo(hwnd, cur.saturating_sub(1));
                            refresh_hotkeys(hwnd);
                            let _ = SetWindowTextW(GetDlgItem(hwnd, ID_LBL_PRESET_INFO as i32).unwrap(), &HSTRING::from("Preset dihapus."));
                        } else {
                            let _ = SetWindowTextW(GetDlgItem(hwnd, ID_LBL_PRESET_INFO as i32).unwrap(), &HSTRING::from("Minimal harus ada 1 preset."));
                        }
                    }
                    ID_COMBO_HK_MOD | ID_COMBO_HK_TOGGLE if code == CBN_SELCHANGE => {
                        let m = SendMessageW(GetDlgItem(hwnd, ID_COMBO_HK_MOD as i32).unwrap(), CB_GETCURSEL, WPARAM(0), LPARAM(0)).0 as usize;
                        let t = SendMessageW(GetDlgItem(hwnd, ID_COMBO_HK_TOGGLE as i32).unwrap(), CB_GETCURSEL, WPARAM(0), LPARAM(0)).0 as usize;
                        {
                            let mut st = state_arc.lock().unwrap();
                            st.config.hotkeys.mod_index = m;
                            st.config.hotkeys.toggle_key_index = t;
                            st.config.save();
                        }
                        refresh_hotkeys(hwnd);
                    }
                    ID_BTN_PICKER => {
                        let cur = {
                            let st = state_arc.lock().unwrap();
                            COLORREF((st.config.r as u32) | ((st.config.g as u32) << 8) | ((st.config.b as u32) << 16))
                        };
                        let mut cc = CHOOSECOLORW {
                            lStructSize: std::mem::size_of::<CHOOSECOLORW>() as u32,
                            hwndOwner: hwnd,
                            rgbResult: cur,
                            lpCustColors: std::ptr::addr_of_mut!(CUSTOM_COLORS) as *mut COLORREF,
                            Flags: CC_FULLOPEN | CC_RGBINIT,
                            ..Default::default()
                        };
                        if ChooseColorW(&mut cc).as_bool() {
                            let c = cc.rgbResult.0;
                            let (r, g, b) = ((c & 0xFF) as u8, ((c >> 8) & 0xFF) as u8, ((c >> 16) & 0xFF) as u8);
                            {
                                let mut st = state_arc.lock().unwrap();
                                st.config.r = r;
                                st.config.g = g;
                                st.config.b = b;
                                st.config.enabled = true;
                                st.is_idle_off = false;
                                st.controller.set_color(r, g, b);
                                st.controller.set_brightness(st.config.brightness);
                                st.config.save();
                            }
                            sync_controls_from_state(hwnd);
                        }
                    }
                    ID_BTN_Q_ORANGE | ID_BTN_Q_CYAN | ID_BTN_Q_WHITE | ID_BTN_Q_RED | ID_BTN_Q_GREEN | ID_BTN_Q_PURPLE => {
                        let (r, g, b) = match id {
                            ID_BTN_Q_ORANGE => (255, 85, 0),
                            ID_BTN_Q_CYAN => (0, 220, 255),
                            ID_BTN_Q_WHITE => (255, 255, 255),
                            ID_BTN_Q_RED => (255, 0, 0),
                            ID_BTN_Q_GREEN => (0, 255, 60),
                            _ => (180, 0, 255),
                        };
                        {
                            let mut st = state_arc.lock().unwrap();
                            st.config.r = r;
                            st.config.g = g;
                            st.config.b = b;
                            st.config.enabled = true;
                            st.is_idle_off = false;
                            st.controller.set_color(r, g, b);
                            st.controller.set_brightness(st.config.brightness);
                            st.config.save();
                        }
                        sync_controls_from_state(hwnd);
                    }
                    ID_CHK_IDLE | ID_CHK_FADE_IN | ID_CHK_FADE_OUT | ID_CHK_HOTKEYS | ID_CHK_GLASS | ID_CHK_STARTUP | ID_CHK_MINIMIZED | ID_CHK_WAKE => {
                        let is_checked = SendMessageW(GetDlgItem(hwnd, id as i32).unwrap(), BM_GETCHECK, WPARAM(0), LPARAM(0)).0 == BST_CHECKED_VAL as isize;
                        let mut apply_ui: Option<(u8, bool)> = None;
                        {
                            let mut st = state_arc.lock().unwrap();
                            match id {
                                ID_CHK_IDLE => st.config.idle_enabled = is_checked,
                                ID_CHK_FADE_IN => st.config.fade_in = is_checked,
                                ID_CHK_FADE_OUT => st.config.fade_out = is_checked,
                                ID_CHK_HOTKEYS => st.config.hotkeys.enabled = is_checked,
                                ID_CHK_GLASS => {
                                    st.config.ui_mica_glass = is_checked;
                                    apply_ui = Some((st.config.ui_opacity, is_checked));
                                }
                                ID_CHK_STARTUP => {
                                    st.config.run_on_startup = is_checked;
                                    st.config.apply_startup_registry();
                                }
                                ID_CHK_MINIMIZED => st.config.start_minimized = is_checked,
                                ID_CHK_WAKE => st.config.reapply_on_wake = is_checked,
                                _ => {}
                            }
                            st.config.save();
                        }
                        if id == ID_CHK_HOTKEYS {
                            refresh_hotkeys(hwnd);
                        }
                        if let Some((op, gl)) = apply_ui {
                            apply_glass_style(hwnd, op, gl);
                        }
                    }
                    ID_BTN_REINIT => {
                        let st_clone = Arc::clone(state_arc);
                        std::thread::spawn(move || {
                            let mut st = st_clone.lock().unwrap();
                            st.controller.force_reinit_after_wake(
                                st.config.r,
                                st.config.g,
                                st.config.b,
                                st.config.brightness,
                                st.config.fade_in,
                            );
                            st.is_idle_off = false;
                        });
                    }
                    _ => {}
                }
            }
        }
        WM_POWERBROADCAST => {
            let event_type = wparam.0 as u32;
            if event_type == PBT_APMRESUMEAUTOMATIC || event_type == PBT_APMRESUMESUSPEND {
                if let Some(state_arc) = GUI_STATE.get() {
                    let st_clone = Arc::clone(state_arc);
                    std::thread::spawn(move || {
                        let mut st = st_clone.lock().unwrap();
                        if st.config.enabled && st.config.reapply_on_wake {
                            st.controller.force_reinit_after_wake(
                                st.config.r,
                                st.config.g,
                                st.config.b,
                                st.config.brightness,
                                st.config.fade_in,
                            );
                            st.is_idle_off = false;
                        }
                    });
                }
            }
        }
        _ => {}
    }
    DefWindowProcW(hwnd, msg, wparam, lparam)
}