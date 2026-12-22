#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

#[cfg(windows)]
fn main() {
    quotra::run();
}

#[cfg(not(windows))]
fn main() {
    eprintln!("QUOTRA is a Windows 11/10 native taskbar widget.");
}
