//! Portable quota, persistence and rendering code shared by the Windows host and regression suite.
pub mod config;
pub mod history;
pub mod i18n;
pub mod notifications;
pub mod privacy;
pub mod providers;
pub mod runtime;
pub mod storage;
pub mod ui;
pub mod updater;

#[cfg(windows)]
mod app;

#[cfg(test)]
mod qa_render_tests;

#[cfg(windows)]
pub fn run() {
    app::run()
}
