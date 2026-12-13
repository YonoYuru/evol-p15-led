#![windows_subsystem = "windows"]

mod clevo_ec;
mod config;
mod gui;
mod idle;

use clevo_ec::ClevoController;
use config::{AppConfig, IdleDetectMode, LedMode};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;
use tray_icon::menu::{Menu, MenuEvent, MenuItem, PredefinedMenuItem};
use tray_icon::{Icon, TrayIconBuilder};

pub struct AppState {
    pub config: AppConfig,
    pub controller: ClevoController,
    pub is_idle_off: bool,
}

pub fn toggle_led(st: &mut AppState) {
    st.config.enabled = !st.config.enabled;
    st.is_idle_off = false;
    if st.config.enabled {
        if st.config.fade_in {
            st.controller.fade_in(st.config.r, st.config.g, st.config.b, st.config.brightness);
        } else {
            st.controller.set_color(st.config.r, st.config.g, st.config.b);
            st.controller.set_brightness(st.config.brightness);
        }
    } else if st.config.fade_out {
        st.controller.fade_out(st.config.brightness);
    } else {
        st.controller.set_brightness(0);
    }
    st.config.save();
}

pub fn apply_preset_slot(st: &mut AppState, slot: usize) {
    if let Some(p) = st.config.presets.get(slot).cloned() {
        st.config.mode = p.mode;
        st.config.r = p.r;
        st.config.g = p.g;
        st.config.b = p.b;
        st.config.brightness = p.brightness;
        st.config.effect_speed = p.effect_speed;
        st.config.enabled = p.mode != LedMode::Off;
        st.is_idle_off = false;

        if st.config.enabled {
            st.controller.set_color(p.r, p.g, p.b);
            st.controller.set_brightness(p.brightness);
        } else {
            st.controller.set_brightness(0);
        }
        st.config.save();
    }
}

fn main() {
    let config = AppConfig::load();
    idle::start_keyboard_monitor();

    let exe_dir = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.to_path_buf()))
        .unwrap_or_else(|| std::path::PathBuf::from("."));

    let dll_path = exe_dir.join("InsydeDCHU.dll");
    let dll_path_str = dll_path.to_string_lossy();

    let controller = match ClevoController::new(&dll_path_str) {
        Ok(ctrl) => ctrl,
        Err(err) => {
            use windows::core::{w, HSTRING};
            use windows::Win32::UI::WindowsAndMessaging::{MessageBoxW, MB_ICONERROR, MB_OK};
            let msg = HSTRING::from(format!(
                "Gagal memuat InsydeDCHU.dll!\nPastikan InsydeDCHU.dll berada di folder yang sama dengan file .exe.\n\nDetail: {}",
                err
            ));
            unsafe {
                MessageBoxW(None, &msg, w!("Error - Colorful EVOL P15 LED"), MB_OK | MB_ICONERROR);
            }
            return;
        }
    };
    if config.enabled && config.mode != LedMode::Off {
        if config.fade_in {
            controller.fade_in(config.r, config.g, config.b, config.brightness);
        } else {
            controller.set_color(config.r, config.g, config.b);
            controller.set_brightness(config.brightness);
        }
    } else {
        controller.set_brightness(0);
    }

    let state = Arc::new(Mutex::new(AppState {
        config,
        controller,
        is_idle_off: false,
    }));

    // 1. Thread Pemantau Idle, Efek Animasi & EC Keep-Alive (Adaptive Sleep)
    let bg_state = Arc::clone(&state);
    thread::spawn(move || {
        let mut phase: f32 = 0.0;
        let mut last_keepalive = std::time::Instant::now();

        loop {
            let sleep_ms = {
                let mut st = bg_state.lock().unwrap();

                if !st.config.enabled || st.config.mode == LedMode::Off {
                    1000
                } else {
                    if st.config.idle_enabled {
                        let kb_only = st.config.idle_detect_mode == IdleDetectMode::KeyboardOnly;
                        let idle_secs = idle::get_idle_seconds(kb_only);

                        if idle_secs >= st.config.idle_timeout_secs && !st.is_idle_off {
                            if st.config.fade_out {
                                st.controller.fade_out(st.config.brightness);
                            } else {
                                st.controller.set_brightness(0);
                            }
                            st.is_idle_off = true;
                        } else if idle_secs < 2 && st.is_idle_off {
                            if st.config.fade_in {
                                st.controller.fade_in(st.config.r, st.config.g, st.config.b, st.config.brightness);
                            } else {
                                st.controller.set_color(st.config.r, st.config.g, st.config.b);
                                st.controller.set_brightness(st.config.brightness);
                            }
                            st.is_idle_off = false;
                            last_keepalive = std::time::Instant::now();
                        }
                    }

                    if st.is_idle_off {
                        500
                    } else if st.config.mode == LedMode::Static {
                        if last_keepalive.elapsed() >= Duration::from_secs(10) {
                            st.controller.set_brightness(st.config.brightness);
                            last_keepalive = std::time::Instant::now();
                        }
                        1000
                    } else {
                        let step = (st.config.effect_speed as f32) * 0.03;
                        phase = (phase + step) % (std::f32::consts::TAU);

                        match st.config.mode {
                            LedMode::Breathing => {
                                let factor = (phase.sin() + 1.0) * 0.5;
                                let br = ((st.config.brightness as f32) * factor) as u8;
                                st.controller.set_brightness(br.max(10));
                            }
                            LedMode::ColorCycle | LedMode::Wave => {
                                let r = ((phase.sin() * 0.5 + 0.5) * 255.0) as u8;
                                let g = (((phase + 2.094).sin() * 0.5 + 0.5) * 255.0) as u8;
                                let b = (((phase + 4.188).sin() * 0.5 + 0.5) * 255.0) as u8;
                                st.controller.set_color(r, g, b);
                            }
                            _ => {}
                        }
                        120
                    }
                }
            };

            thread::sleep(Duration::from_millis(sleep_ms));
        }
    });

    // 2. Bangun System Tray Menu
    let tray_menu = Menu::new();
    let item_open = MenuItem::new("Open Dashboard", true, None);
    let item_toggle = MenuItem::new("Toggle LED (On / Off)", true, None);
    let item_p1 = MenuItem::new("Preset 1", true, None);
    let item_p2 = MenuItem::new("Preset 2", true, None);
    let item_p3 = MenuItem::new("Preset 3", true, None);
    let item_pause_idle = MenuItem::new("Toggle Idle Auto-Off", true, None);
    let item_reinit = MenuItem::new("Paksa Refresh LED (Fix Bug)", true, None);
    let item_exit = MenuItem::new("Exit", true, None);

    tray_menu
        .append_items(&[
            &item_open,
            &PredefinedMenuItem::separator(),
            &item_toggle,
            &PredefinedMenuItem::separator(),
            &item_p1,
            &item_p2,
            &item_p3,
            &PredefinedMenuItem::separator(),
            &item_pause_idle,
            &item_reinit,
            &PredefinedMenuItem::separator(),
            &item_exit,
        ])
        .unwrap();

    let icon_rgba: Vec<u8> = (0..16 * 16).flat_map(|_| [255u8, 85, 0, 255]).collect();
    let icon = Icon::from_rgba(icon_rgba, 16, 16).unwrap();

    let _tray_icon = TrayIconBuilder::new()
        .with_menu(Box::new(tray_menu))
        .with_tooltip("Colorful EVOL P15 LED Controller (Rust Native)")
        .with_icon(icon)
        .build()
        .unwrap();

    // 3. Thread Handler Menu System Tray
    let menu_state = Arc::clone(&state);
    let open_id = item_open.id().clone();
    let toggle_id = item_toggle.id().clone();
    let p1_id = item_p1.id().clone();
    let p2_id = item_p2.id().clone();
    let p3_id = item_p3.id().clone();
    let idle_id = item_pause_idle.id().clone();
    let reinit_id = item_reinit.id().clone();
    let exit_id = item_exit.id().clone();

    thread::spawn(move || {
        let menu_channel = MenuEvent::receiver();
        while let Ok(event) = menu_channel.recv() {
            if event.id == open_id {
                gui::show_dashboard();
                continue;
            }
            if event.id == exit_id {
                std::process::exit(0);
            }

            let mut st = menu_state.lock().unwrap();
            if event.id == toggle_id {
                toggle_led(&mut st);
            } else if event.id == p1_id {
                apply_preset_slot(&mut st, 0);
            } else if event.id == p2_id {
                apply_preset_slot(&mut st, 1);
            } else if event.id == p3_id {
                apply_preset_slot(&mut st, 2);
            } else if event.id == idle_id {
                st.config.idle_enabled = !st.config.idle_enabled;
                st.config.save();
            } else if event.id == reinit_id {
                st.controller.force_reinit_after_wake(
                    st.config.r,
                    st.config.g,
                    st.config.b,
                    st.config.brightness,
                    st.config.fade_in,
                );
                st.is_idle_off = false;
            }
        }
    });

    gui::run_main_window(state);
}