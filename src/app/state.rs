use super::*;

pub(super) struct SharedState {
    pub(super) quotas: Arc<RwLock<Vec<QuotaInfo>>>,
    pub(super) writer: Writer,
    pub(super) history: Arc<crate::history::HistoryStore>,
    pub(super) update_state: Arc<RwLock<UpdateState>>,
    pub(super) refresh: Arc<Refresh>,
    pub(super) endpoint: Endpoint,
    pub(super) config: AppConfig,
    pub(super) pending_save: bool,
    pub(super) hotkey_registered: bool,
    pub(super) renderer: std::rc::Rc<Renderer>,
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
    pub(super) pill_metrics: Option<(f32, bool)>,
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

impl SharedState {
    pub(super) fn visible_quotas(&self) -> Vec<QuotaInfo> {
        let quotas = self.quotas.read().unwrap_or_else(|p| p.into_inner());
        self.config.filter_and_order_quotas(&quotas)
    }
    pub(super) fn navigate(&mut self, view: FlyoutView, dir: i32) {
        self.view = view;
        self.animation.view_slide_dir = dir;
        self.animation.view_changed_at = Some(std::time::Instant::now());
        self.flyout_hover = None;
    }
}

impl Animation {
    pub(super) fn set_running(&mut self, desired: bool) -> bool {
        std::mem::replace(&mut self.anim_running, desired) != desired
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn animation_timer_only_changes_on_edges_and_can_retry() {
        let mut animation = Animation::default();
        assert!(!animation.set_running(false));
        assert!(animation.set_running(true));
        assert!(!animation.set_running(true));
        assert!(animation.set_running(false));
        assert!(!animation.set_running(false));
        assert!(animation.set_running(true));
    }
}
