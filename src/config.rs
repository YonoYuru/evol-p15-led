use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;
use winreg::enums::*;
use winreg::RegKey;

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
pub enum LedMode {
    Static = 0,
    Breathing = 1,
    ColorCycle = 2,
    Wave = 3,
    Off = 4,
}

impl LedMode {
    pub fn from_index(idx: usize) -> Self {
        match idx {
            0 => Self::Static,
            1 => Self::Breathing,
            2 => Self::ColorCycle,
            3 => Self::Wave,
            _ => Self::Off,
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
pub enum IdleDetectMode {
    AllInput = 0,
    KeyboardOnly = 1,
}

impl IdleDetectMode {
    pub fn from_index(idx: usize) -> Self {
        match idx {
            1 => Self::KeyboardOnly,
            _ => Self::AllInput,
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Preset {
    pub name: String,
    pub mode: LedMode,
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub brightness: u8,
    pub effect_speed: u8,
    #[serde(default)]
    pub hotkey_mods: u32, // Bitmask: 1=Alt, 2=Ctrl, 4=Shift
    #[serde(default)]
    pub hotkey_vk: u32,   // Virtual Key Code (0 = Nonaktif)
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct HotkeyConfig {
    pub enabled: bool,
    pub mod_index: usize,        // 0: Ctrl+Alt, 1: Ctrl+Shift, 2: Alt+Shift (untuk Toggle & Brightness)
    pub toggle_key_index: usize, // 0: 0, 1: L, 2: F4
}

impl Default for HotkeyConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            mod_index: 0,
            toggle_key_index: 0,
        }
    }
}

fn default_presets() -> Vec<Preset> {
    vec![
        Preset {
            name: "Gaming".to_string(),
            mode: LedMode::Static,
            r: 255,
            g: 0,
            b: 0,
            brightness: 255,
            effect_speed: 5,
            hotkey_mods: 3, // Ctrl + Alt
            hotkey_vk: 0x31, // '1'
        },
        Preset {
            name: "Office".to_string(),
            mode: LedMode::Static,
            r: 255,
            g: 255,
            b: 255,
            brightness: 190,
            effect_speed: 5,
            hotkey_mods: 3,
            hotkey_vk: 0x32, // '2'
        },
        Preset {
            name: "Night".to_string(),
            mode: LedMode::Static,
            r: 255,
            g: 85,
            b: 0,
            brightness: 102,
            effect_speed: 5,
            hotkey_mods: 3,
            hotkey_vk: 0x33, // '3'
        },
    ]
}

fn default_idle_mode() -> IdleDetectMode {
    IdleDetectMode::AllInput
}

fn default_opacity() -> u8 {
    230
}

fn default_glass() -> bool {
    false
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct AppConfig {
    pub enabled: bool,
    pub mode: LedMode,
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub brightness: u8,
    pub effect_speed: u8,
    pub idle_enabled: bool,
    pub idle_timeout_secs: u64,
    #[serde(default = "default_idle_mode")]
    pub idle_detect_mode: IdleDetectMode,
    pub fade_in: bool,
    pub fade_out: bool,
    pub run_on_startup: bool,
    pub start_minimized: bool,
    pub reapply_on_wake: bool,
    #[serde(default = "default_opacity")]
    pub ui_opacity: u8,
    #[serde(default = "default_glass")]
    pub ui_mica_glass: bool,
    #[serde(default = "default_presets")]
    pub presets: Vec<Preset>,
    #[serde(default)]
    pub hotkeys: HotkeyConfig,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            mode: LedMode::Static,
            r: 255,
            g: 85,
            b: 0,
            brightness: 204,
            effect_speed: 5,
            idle_enabled: true,
            idle_timeout_secs: 300,
            idle_detect_mode: IdleDetectMode::AllInput,
            fade_in: true,
            fade_out: true,
            run_on_startup: true,
            start_minimized: true,
            reapply_on_wake: true,
            ui_opacity: 230,
            ui_mica_glass: true,
            presets: default_presets(),
            hotkeys: HotkeyConfig::default(),
        }
    }
}

impl AppConfig {
    fn config_path() -> PathBuf {
        let mut path = dirs::config_dir().unwrap_or_else(|| PathBuf::from("."));
        path.push("EvolP15Led");
        fs::create_dir_all(&path).ok();
        path.push("config.toml");
        path
    }

    pub fn load() -> Self {
        let path = Self::config_path();
        if let Ok(content) = fs::read_to_string(&path) {
            if let Ok(mut cfg) = toml::from_str::<AppConfig>(&content) {
                if cfg.presets.is_empty() {
                    cfg.presets = default_presets();
                }
                cfg.apply_startup_registry();
                return cfg;
            }
        }
        let default_cfg = Self::default();
        default_cfg.save();
        default_cfg.apply_startup_registry();
        default_cfg
    }

    pub fn save(&self) {
        let path = Self::config_path();
        if let Ok(toml_str) = toml::to_string_pretty(self) {
            fs::write(path, toml_str).ok();
        }
    }

    pub fn apply_startup_registry(&self) {
        let hkcu = RegKey::predef(HKEY_CURRENT_USER);
        if let Ok((key, _)) = hkcu.create_subkey("Software\\Microsoft\\Windows\\CurrentVersion\\Run") {
            let app_name = "EvolP15LedController";
            if self.run_on_startup {
                if let Ok(exe_path) = std::env::current_exe() {
                    let quoted_path = format!("\"{}\"", exe_path.to_string_lossy());
                    let _ = key.set_value(app_name, &quoted_path);
                }
            } else {
                let _ = key.delete_value(app_name);
            }
        }
    }
}