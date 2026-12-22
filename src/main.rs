#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod config;
mod history;
mod i18n;
mod notifications;
mod privacy;
mod providers;
mod storage;
mod ui;
mod updater;

#[cfg(windows)]
fn main() {
    app::run();
}

#[cfg(not(windows))]
fn main() {
    eprintln!("QUOTRA is a Windows 11/10 native taskbar widget.");
}

#[cfg(windows)]
mod app;

#[cfg(test)]
mod qa_render_tests;
