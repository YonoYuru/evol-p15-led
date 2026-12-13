use libloading::{Library, Symbol};
use std::path::Path;
use std::thread;
use std::time::Duration;

type SetDchuDataFn = unsafe extern "C" fn(command: u32, buffer: *mut u8, length: u32) -> i32;

pub struct ClevoController {
    set_dchu_data: Symbol<'static, SetDchuDataFn>,
}

impl ClevoController {
    pub fn new(dll_path: &str) -> Result<Self, String> {
        if !Path::new(dll_path).exists() {
            return Err(format!("DLL tidak ditemukan di: {}", dll_path));
        }

        unsafe {
            let lib = Library::new(dll_path).map_err(|e| e.to_string())?;
            let lib_static: &'static Library = Box::leak(Box::new(lib));
            let set_dchu_data: Symbol<'static, SetDchuDataFn> = lib_static
                .get(b"SetDCHU_Data\0")
                .map_err(|e| format!("Gagal memuat SetDCHU_Data: {}", e))?;

            Ok(Self { set_dchu_data })
        }
    }

    fn send_kb_cmd(&self, payload: [u8; 4]) {
        let mut buf = payload;
        unsafe {
            (self.set_dchu_data)(103, buf.as_mut_ptr(), 4);
        }
    }

    pub fn set_color(&self, r: u8, g: u8, b: u8) {
        self.send_kb_cmd([g, r, b, 0xF0]);
    }

    pub fn set_brightness(&self, level: u8) {
        self.send_kb_cmd([level, 0x00, 0x00, 0xF4]);
    }

    pub fn fade_in(&self, r: u8, g: u8, b: u8, target_brightness: u8) {
        self.set_brightness(0);
        self.set_color(r, g, b);
        let steps = 15;
        for i in 1..=steps {
            let br = ((target_brightness as f32) * (i as f32 / steps as f32)) as u8;
            self.set_brightness(br);
            thread::sleep(Duration::from_millis(25));
        }
        self.set_brightness(target_brightness);
    }

    pub fn fade_out(&self, current_brightness: u8) {
        let steps = 15;
        for i in (0..steps).rev() {
            let br = ((current_brightness as f32) * (i as f32 / steps as f32)) as u8;
            self.set_brightness(br);
            thread::sleep(Duration::from_millis(25));
        }
        self.set_brightness(0);
    }

    pub fn force_reinit_after_wake(&self, r: u8, g: u8, b: u8, brightness: u8, use_fade_in: bool) {
        thread::sleep(Duration::from_millis(1500));
        self.set_brightness(0);
        thread::sleep(Duration::from_millis(80));
        if use_fade_in {
            self.fade_in(r, g, b, brightness);
        } else {
            self.set_color(r, g, b);
            thread::sleep(Duration::from_millis(50));
            self.set_brightness(brightness);
        }
    }
}