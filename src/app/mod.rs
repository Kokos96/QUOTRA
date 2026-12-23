use crate::config::{set_autostart, AppConfig};
use crate::history::UsageHistory;
use crate::notifications::{show_windows_toast, NotificationEngine};
use crate::providers::{
    antigravity::AntigravityProvider, codex::CodexProvider, QuotaInfo, QuotaProvider,
};
use crate::runtime::Refresh;
use crate::ui::flyout::win::{apply_flyout, prepare_flyout};
use crate::ui::flyout::{FlyoutAction, FlyoutLayout, FlyoutView, SettingsTab};
use crate::ui::quickview::win::{apply_quickview, prepare_quickview};
use crate::ui::render::Renderer;
use crate::ui::taskbar::win::{apply_taskbar_pill, prepare_taskbar_pill};
use crate::ui::taskbar::{PillInteraction, TaskbarAnchor};
use crate::updater::{check_latest_release, open_releases_page, open_url, UpdateState};
use std::cell::RefCell;
use std::sync::{atomic::Ordering, Arc, RwLock};
use windows::core::PCWSTR;
use windows::Win32::Foundation::{
    GetLastError, ERROR_ALREADY_EXISTS, HWND, LPARAM, LRESULT, POINT, WPARAM,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Threading::CreateMutexW;
use windows::Win32::UI::HiDpi::{
    SetProcessDpiAwarenessContext, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2,
};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    RegisterHotKey, TrackMouseEvent, UnregisterHotKey, HOT_KEY_MODIFIERS, MOD_CONTROL, MOD_SHIFT,
    TME_LEAVE, TRACKMOUSEEVENT, VK_ESCAPE, VK_F5, VK_LEFT, VK_RIGHT,
};
use windows::Win32::UI::WindowsAndMessaging::{
    AppendMenuW, CreatePopupMenu, CreateWindowExW, DefWindowProcW, DestroyMenu, DestroyWindow,
    DispatchMessageW, GetCursorPos, GetMessageW, KillTimer, LoadCursorW, PostMessageW,
    PostQuitMessage, RegisterClassW, RegisterWindowMessageW, SetForegroundWindow, SetTimer,
    ShowWindow, TrackPopupMenu, TranslateMessage, HMENU, IDC_ARROW, MF_CHECKED, MF_SEPARATOR,
    MF_STRING, MF_UNCHECKED, MSG, SW_HIDE, SW_SHOW, SW_SHOWNOACTIVATE, TPM_BOTTOMALIGN,
    TPM_LEFTALIGN, TPM_NONOTIFY, TPM_RETURNCMD, WA_INACTIVE, WM_ACTIVATE, WM_APP, WM_DESTROY,
    WM_HOTKEY, WM_KEYDOWN, WM_LBUTTONDOWN, WM_LBUTTONUP, WM_MOUSEMOVE, WM_POWERBROADCAST,
    WM_RBUTTONUP, WM_TIMER, WNDCLASSW, WS_EX_LAYERED, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW,
    WS_EX_TOPMOST, WS_POPUP,
};

const WM_MOUSELEAVE: u32 = 0x02A3;
const WM_APP_DATA_UPDATED: u32 = WM_APP + 1;
const WM_APP_UPDATE_CHECKED: u32 = WM_APP + 2;
const WM_APP_CSV: u32 = WM_APP + 3;
const WM_APP_BACKUP: u32 = WM_APP + 4;
const WM_APP_HISTORY: u32 = WM_APP + 5;
const WM_APP_REFRESHING: u32 = WM_APP + 6;
const TIMER_SYNC_ID: usize = 1;
const TIMER_ANIM_ID: usize = 2;
const TIMER_HOVER_ID: usize = 3;
const TIMER_RESUME_ID: usize = 4;
const HOTKEY_ID: i32 = 777;
const PBT_APMRESUMESUSPEND: usize = 0x0007;
const PBT_APMRESUMEAUTOMATIC: usize = 0x0012;

const CMD_REFRESH: u32 = 1001;
const CMD_CYCLE_MODE: u32 = 1002;
const CMD_AUTOSTART: u32 = 1003;
const CMD_QUIT: u32 = 1004;

mod io;
use io::{Job, Writer};
mod state;
use state::*;
mod bootstrap;
mod shell_events;
pub(crate) use bootstrap::run;
mod poller;
use poller::*;
mod platform;
use platform::*;
mod presentation;
use presentation::*;
mod actions;
use actions::*;
mod messages;
use messages::*;
