#![windows_subsystem = "windows"]

mod clipboard;
mod backup_io;
mod commands;
mod egui_app;
mod error;
mod ffi;
mod focus;
mod hotkey_service;
mod hotkeys;
mod input;
mod menu_model;
mod settings;
mod update_check;

use crate::error::{AppError, AppResult};
use crate::ffi::*;
use crate::settings::{self as settings_mod, Keybinds, Settings, Sib, WindowState};
use eframe::egui;

fn show_error(title: &str, message: &str) {
    let title_w: Vec<u16> = title.encode_utf16().chain(std::iter::once(0)).collect();
    let msg_w: Vec<u16> = message.encode_utf16().chain(std::iter::once(0)).collect();
    unsafe { MessageBoxW(0, msg_w.as_ptr(), title_w.as_ptr(), MB_OK | MB_ICONERROR); }
}

fn main() {
    let mutex_name: Vec<u16> = "Local\\SDToolRustSingleInstance\0".encode_utf16().collect();
    let instance_mutex = unsafe { CreateMutexW(std::ptr::null_mut(), 0, mutex_name.as_ptr()) };
    if instance_mutex == 0 || unsafe { GetLastError() } == 183 { return; }
    let _instance_mutex = instance_mutex;

    std::panic::set_hook(Box::new(|info| {
        let message = info.payload().downcast_ref::<&str>().map(|s| (*s).to_string())
            .or_else(|| info.payload().downcast_ref::<String>().cloned())
            .unwrap_or_else(|| "unknown panic".to_string());
        let location = info.location().map(|loc| format!("{}:{}:{}", loc.file(), loc.line(), loc.column())).unwrap_or_default();
        show_error("SD Tool Panic", &format!("{message}\n\n{location}"));
    }));

    if let Err(error) = run() { show_error("SD Tool Error", &error.to_string()); }
}

fn run() -> AppResult<()> {
    settings_mod::init_defaults()?;
    let settings = Settings::load()?;
    let keybinds = Keybinds::load()?;
    let sib = Sib::load()?;
    let window_state = WindowState::load().unwrap_or_default();

    let width = window_state.width.clamp(480, 1100) as f32;
    let height = window_state.height.clamp(580, 1100) as f32;
    let position = [window_state.x.max(0) as f32, window_state.y.max(0) as f32];
    let icon = image::load_from_memory(include_bytes!("../LSSD.png"))
        .map_err(|error| AppError::other(format!("Could not load LSSD logo: {error}")))?
        .to_rgba8();
    let icon_data = egui::IconData {
        width: icon.width(),
        height: icon.height(),
        rgba: icon.into_raw(),
    };
    let native_options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("SD Tool")
            .with_icon(icon_data)
            .with_inner_size([width, height])
            .with_min_inner_size([460.0, 540.0])
            .with_window_level(if settings.get_bool_or("always_on_top", true) {
                egui::WindowLevel::AlwaysOnTop
            } else {
                egui::WindowLevel::Normal
            })
            .with_position(position),
        renderer: eframe::Renderer::Glow,
        ..Default::default()
    };

    eframe::run_native(
        "SD Tool",
        native_options,
        Box::new(move |cc| Ok(Box::new(egui_app::SdToolApp::new(settings, keybinds, sib, window_state, cc)))),
    ).map_err(|error| AppError::other(error.to_string()))
}
