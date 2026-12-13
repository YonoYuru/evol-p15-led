use std::mem::size_of;
use std::sync::atomic::{AtomicU64, Ordering};
use std::thread;
use windows::Win32::Foundation::{LPARAM, LRESULT, WPARAM};
use windows::Win32::System::SystemInformation::GetTickCount64;
use windows::Win32::UI::Input::KeyboardAndMouse::{GetLastInputInfo, LASTINPUTINFO};
use windows::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, DispatchMessageW, GetMessageW, SetWindowsHookExW, TranslateMessage,
    MSG, WH_KEYBOARD_LL, WM_KEYDOWN, WM_SYSKEYDOWN,
};

static LAST_KB_TICK: AtomicU64 = AtomicU64::new(0);

unsafe extern "system" fn kb_hook_proc(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if code >= 0 {
        let msg = wparam.0 as u32;
        if msg == WM_KEYDOWN || msg == WM_SYSKEYDOWN {
            LAST_KB_TICK.store(GetTickCount64(), Ordering::Relaxed);
        }
    }
    CallNextHookEx(None, code, wparam, lparam)
}

/// Menjalankan pemantau keyboard ringan (event-driven, 0% CPU saat idle)
pub fn start_keyboard_monitor() {
    LAST_KB_TICK.store(unsafe { GetTickCount64() }, Ordering::Relaxed);
    thread::spawn(|| unsafe {
        let _hook = SetWindowsHookExW(WH_KEYBOARD_LL, Some(kb_hook_proc), None, 0);
        let mut msg = MSG::default();
        while GetMessageW(&mut msg, None, 0, 0).into() {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    });
}

/// Mengembalikan durasi idle dalam detik (keyboard_only = true: hanya keyboard, false: semua interaksi)
pub fn get_idle_seconds(keyboard_only: bool) -> u64 {
    unsafe {
        let current_tick = GetTickCount64();
        if keyboard_only {
            let last = LAST_KB_TICK.load(Ordering::Relaxed);
            return current_tick.saturating_sub(last) / 1000;
        }

        let mut lii = LASTINPUTINFO {
            cbSize: size_of::<LASTINPUTINFO>() as u32,
            dwTime: 0,
        };

        if GetLastInputInfo(&mut lii).as_bool() {
            let elapsed_ms = (current_tick as u32).wrapping_sub(lii.dwTime);
            return (elapsed_ms / 1000) as u64;
        }
    }
    0
}