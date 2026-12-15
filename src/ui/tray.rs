use anyhow::Result;
use tray_icon::menu::{Menu, MenuItem, PredefinedMenuItem};
use tray_icon::{Icon, TrayIcon, TrayIconBuilder};

const LOGO_PNG: &[u8] = include_bytes!("../../logo/white/QUOTRA_White.png");

pub struct TrayState {
    pub _tray: TrayIcon,
    pub toggle_id: tray_icon::menu::MenuId,
    pub refresh_id: tray_icon::menu::MenuId,
    pub quit_id: tray_icon::menu::MenuId,
}

pub fn load_tray_icon() -> Result<Icon> {
    let img = image::load_from_memory(LOGO_PNG)?.into_rgba8();
    let (width, height) = img.dimensions();
    let icon = Icon::from_rgba(img.into_raw(), width, height)?;
    Ok(icon)
}

pub fn create_tray() -> Result<TrayState> {
    let icon = load_tray_icon()?;
    let menu = Menu::new();
    let toggle_item = MenuItem::new("Показати / Сховати", true, None);
    let refresh_item = MenuItem::new("Оновити зараз", true, None);
    let quit_item = MenuItem::new("Вихід", true, None);

    menu.append(&toggle_item)?;
    menu.append(&refresh_item)?;
    menu.append(&PredefinedMenuItem::separator())?;
    menu.append(&quit_item)?;

    let tray = TrayIconBuilder::new()
        .with_menu(Box::new(menu))
        .with_tooltip("QUOTRA — AI Limits")
        .with_icon(icon)
        .build()?;

    Ok(TrayState {
        _tray: tray,
        toggle_id: toggle_item.id().clone(),
        refresh_id: refresh_item.id().clone(),
        quit_id: quit_item.id().clone(),
    })
}
