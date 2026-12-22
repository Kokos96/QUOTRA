use super::*;

pub(super) struct SharedState {
    pub(super) quotas: Arc<RwLock<Vec<QuotaInfo>>>,
    pub(super) history: Arc<crate::history::HistoryStore>,
    pub(super) update_state: Arc<RwLock<UpdateState>>,
    pub(super) refresh: Arc<Refresh>,
    pub(super) endpoint: Endpoint,
    pub(super) config: AppConfig,
    pub(super) pending_save: bool,
    pub(super) hotkey_registered: bool,
    pub(super) renderer: Renderer,
    pub(super) notif_engine: NotificationEngine,
    pub(super) pill_hwnd: HWND,
    pub(super) flyout_hwnd: HWND,
    pub(super) quickview_hwnd: HWND,
    pub(super) taskbar_created_msg: u32,
    pub(super) pill_hovered: bool,
    pub(super) pill_pressed: bool,
    pub(super) quickview_open: bool,
    pub(super) flyout_open: bool,
    pub(super) view: FlyoutView,
    pub(super) flyout_hover: Option<FlyoutAction>,
    pub(super) flyout_pressed: Option<FlyoutAction>,
    pub(super) flyout_layout: FlyoutLayout,
    pub(super) last_anchor: Option<TaskbarAnchor>,
    pub(super) animation: Animation,
    pub(super) backup_note: Option<String>,
}

thread_local! {
    pub(super) static APP: RefCell<Option<SharedState>> = const { RefCell::new(None) };
}

#[derive(Default)]
pub(super) struct Animation {
    pub(super) flyout_opened_at: Option<std::time::Instant>,
    pub(super) view_changed_at: Option<std::time::Instant>,
    pub(super) view_slide_dir: i32,
    pub(super) tween_from: Vec<QuotaInfo>,
    pub(super) tween_started_at: Option<std::time::Instant>,
    pub(super) refresh_angle: f32,
    pub(super) anim_running: bool,
}
