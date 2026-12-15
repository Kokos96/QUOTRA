#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod providers;
mod ui;

use anyhow::Result;

#[tokio::main]
async fn main() -> Result<()> {
    // TODO: Initialize tray icon, background quota polling, and egui popover window
    println!("QuotaPulse starting...");
    Ok(())
}
