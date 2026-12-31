#![cfg_attr(windows, windows_subsystem = "windows")]

#[cfg(windows)]
mod app;
#[cfg(windows)]
mod extras;
#[cfg(windows)]
mod features;
#[cfg(windows)]
mod motion;
#[cfg(windows)]
mod robot;
#[cfg(windows)]
mod settings;
#[cfg(windows)]
mod system;
#[cfg(windows)]
mod win;

#[cfg(windows)]
fn fail(detail: &str) {
    settings::log(&format!("fatal: {detail}"));
    win::error_dialog(&format!(
        "phyIsland tidak bisa berjalan.\n\n{detail}\n\nLog: %APPDATA%\\phyIsland\\log.txt\n\
         Jika masalahnya grafis (OpenGL), perbarui driver GPU atau set variabel \
         lingkungan SLINT_BACKEND=winit-software."
    ));
}

#[cfg(windows)]
fn main() {
    std::panic::set_hook(Box::new(|p| fail(&p.to_string())));
    if !win::single_instance() {
        return;
    }
    if let Err(e) = app::run() {
        fail(&e.to_string());
    }
}

#[cfg(not(windows))]
fn main() {
    eprintln!("phyIsland hanya berjalan di Windows.");
}
