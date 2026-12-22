use crate::i18n::Lang;
use crate::providers::QuotaInfo;
use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NotifTier {
    Normal,
    Warn20,
    Crit10,
    Crit5,
    Exhausted,
}

impl NotifTier {
    pub fn from_pct(pct: f32) -> Self {
        if pct <= 0.5 {
            Self::Exhausted
        } else if pct <= 5.0 {
            Self::Crit5
        } else if pct <= 10.0 {
            Self::Crit10
        } else if pct <= 20.0 {
            Self::Warn20
        } else {
            Self::Normal
        }
    }

    fn severity(&self) -> u8 {
        match self {
            Self::Normal => 0,
            Self::Warn20 => 1,
            Self::Crit10 => 2,
            Self::Crit5 => 3,
            Self::Exhausted => 4,
        }
    }
}

#[derive(Debug, Clone)]
pub struct PendingToast {
    pub title: String,
    pub body: String,
    pub is_warning: bool,
}

#[derive(Default)]
pub struct NotificationEngine {
    last_tier: HashMap<String, (Option<String>, NotifTier)>,
}

impl NotificationEngine {
    /// Evaluates quotas and returns deduplicated toast notifications (only on state transitions!).
    pub fn evaluate(
        &mut self,
        quotas: &[QuotaInfo],
        enabled: bool,
        lang: Lang,
    ) -> Vec<PendingToast> {
        let mut toasts = Vec::new();
        for q in quotas {
            // Never trigger alerts on Stale, Offline, Unknown, or missing 5h quota data
            if !q.status.has_fresh_data() {
                continue;
            }
            let Some(w) = q.primary_5h_window() else {
                continue;
            };
            if !w.remaining_percent.is_finite() {
                continue;
            }
            let cur = NotifTier::from_pct(w.remaining_percent);
            let prev = self
                .last_tier
                .insert(q.id.clone(), (q.account_scope.clone(), cur))
                .filter(|(scope, _)| *scope == q.account_scope)
                .map(|(_, tier)| tier);

            if !enabled {
                continue;
            }
            let Some(prev_tier) = prev else {
                // First observation on startup: seed state without spamming
                continue;
            };

            if cur.severity() > prev_tier.severity() {
                let (title, body) = match (lang, cur) {
                    (Lang::Uk, NotifTier::Warn20) => (
                        format!(
                            "QUOTRA · {} — залишилось {:.0}%",
                            q.provider_name, w.remaining_percent
                        ),
                        "5-годинний ліміт опустився нижче 20%.".to_string(),
                    ),
                    (Lang::Uk, NotifTier::Crit10) => (
                        format!(
                            "QUOTRA · {} — критично {:.0}%",
                            q.provider_name, w.remaining_percent
                        ),
                        "5-годинний ліміт нижче 10%.".to_string(),
                    ),
                    (Lang::Uk, NotifTier::Crit5) => (
                        format!(
                            "QUOTRA · {} — майже вичерпано ({:.0}%)",
                            q.provider_name, w.remaining_percent
                        ),
                        "Залишилось менше 5% ресурсу.".to_string(),
                    ),
                    (Lang::Uk, NotifTier::Exhausted) => (
                        format!("QUOTRA · {} — ліміт вичерпано (0%)", q.provider_name),
                        "Очікуйте скидання 5-годинного вікна.".to_string(),
                    ),
                    (Lang::En, NotifTier::Warn20) => (
                        format!(
                            "QUOTRA · {} — {:.0}% left",
                            q.provider_name, w.remaining_percent
                        ),
                        "5-hour quota dropped below 20%.".to_string(),
                    ),
                    (Lang::En, NotifTier::Crit10) => (
                        format!(
                            "QUOTRA · {} — critical {:.0}%",
                            q.provider_name, w.remaining_percent
                        ),
                        "5-hour quota dropped below 10%.".to_string(),
                    ),
                    (Lang::En, NotifTier::Crit5) => (
                        format!(
                            "QUOTRA · {} — almost empty ({:.0}%)",
                            q.provider_name, w.remaining_percent
                        ),
                        "Less than 5% quota remaining.".to_string(),
                    ),
                    (Lang::En, NotifTier::Exhausted) => (
                        format!("QUOTRA · {} — quota exhausted (0%)", q.provider_name),
                        "Waiting for the 5-hour window to reset.".to_string(),
                    ),
                    (_, NotifTier::Normal) => continue,
                };
                toasts.push(PendingToast {
                    title,
                    body,
                    is_warning: cur.severity() >= 2,
                });
            } else if prev_tier.severity() >= 1
                && cur == NotifTier::Normal
                && w.remaining_percent >= 95.0
            {
                let (title, body) = match lang {
                    Lang::Uk => (
                        format!(
                            "QUOTRA · {} відновлено ({:.0}%)",
                            q.provider_name, w.remaining_percent
                        ),
                        "5-годинний ліміт успішно скинувся.".to_string(),
                    ),
                    Lang::En => (
                        format!(
                            "QUOTRA · {} restored ({:.0}%)",
                            q.provider_name, w.remaining_percent
                        ),
                        "5-hour quota window has reset.".to_string(),
                    ),
                };
                toasts.push(PendingToast {
                    title,
                    body,
                    is_warning: false,
                });
            }
        }
        toasts
    }
}

#[cfg(windows)]
const TOAST_ID: u32 = 9001;

#[cfg(windows)]
pub fn remove_windows_toast(hwnd: windows::Win32::Foundation::HWND) {
    use windows::Win32::UI::Shell::{Shell_NotifyIconW, NIM_DELETE, NOTIFYICONDATAW};
    let nid = NOTIFYICONDATAW {
        cbSize: std::mem::size_of::<NOTIFYICONDATAW>() as u32,
        hWnd: hwnd,
        uID: TOAST_ID,
        ..Default::default()
    };
    // SAFETY: the window is borrowed during teardown, and the shell copies nid.
    // An absent icon (e.g. after Explorer restart) needs no cleanup.
    unsafe {
        let _ = Shell_NotifyIconW(NIM_DELETE, &nid);
    }
}

#[cfg(windows)]
pub fn show_windows_toast(hwnd: windows::Win32::Foundation::HWND, toast: &PendingToast) {
    use windows::Win32::UI::Shell::{
        Shell_NotifyIconW, NIF_INFO, NIF_TIP, NIIF_INFO, NIIF_WARNING, NIM_ADD, NIM_MODIFY,
        NOTIFYICONDATAW,
    };

    fn write_utf16(dst: &mut [u16], s: &str) {
        let mut i = 0;
        for u in s.encode_utf16() {
            if i + 1 >= dst.len() {
                break;
            }
            dst[i] = u;
            i += 1;
        }
        if i < dst.len() {
            dst[i] = 0;
        }
    }

    let mut nid = NOTIFYICONDATAW {
        cbSize: std::mem::size_of::<NOTIFYICONDATAW>() as u32,
        hWnd: hwnd,
        uID: TOAST_ID,
        uFlags: NIF_INFO | NIF_TIP,
        dwInfoFlags: if toast.is_warning {
            NIIF_WARNING
        } else {
            NIIF_INFO
        },
        ..Default::default()
    };
    write_utf16(&mut nid.szTip, "QUOTRA");
    write_utf16(&mut nid.szInfoTitle, &toast.title);
    write_utf16(&mut nid.szInfo, &toast.body);

    // SAFETY: the live owner window is borrowed, and all notification text
    // resides in bounded NUL-terminated arrays for the duration of the calls.
    // Let the shell tell us whether the icon survived an Explorer restart.
    unsafe {
        if !Shell_NotifyIconW(NIM_MODIFY, &nid).as_bool()
            && Shell_NotifyIconW(NIM_ADD, &nid).as_bool()
        {
            let _ = Shell_NotifyIconW(NIM_MODIFY, &nid);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::providers::{AvailabilityStatus, QuotaWindow};
    use chrono::Utc;

    fn mk_q(pct: f32) -> Vec<QuotaInfo> {
        vec![QuotaInfo {
            account_scope: None,
            id: "codex".into(),
            short_name: "CDX".into(),
            provider_name: "Codex".into(),
            plan: None,
            windows: vec![QuotaWindow {
                id: "5h".into(),
                label: "5h".into(),
                remaining_percent: pct,
                used_percent: 100.0 - pct,
                reset_at: None,
            }],
            last_updated: Utc::now(),
            data_source: "test".into(),
            status: AvailabilityStatus::Connected,
            status_note: None,
        }]
    }

    #[test]
    fn switched_account_does_not_trigger_threshold() {
        let mut engine = NotificationEngine::default();
        let mut a = mk_q(80.0);
        a[0].account_scope = Some("a".into());
        let mut b = mk_q(5.0);
        b[0].account_scope = Some("b".into());
        assert!(engine.evaluate(&a, true, Lang::En).is_empty());
        assert!(engine.evaluate(&b, true, Lang::En).is_empty());
    }

    #[test]
    fn test_notification_deduplication_and_restore() {
        let mut eng = NotificationEngine::default();
        // Startup seed: no toast
        assert!(eng.evaluate(&mk_q(80.0), true, Lang::Uk).is_empty());
        // Drop to 18% -> Warn20
        assert_eq!(eng.evaluate(&mk_q(18.0), true, Lang::Uk).len(), 1);
        // Same tier 15% -> deduplicated!
        assert!(eng.evaluate(&mk_q(15.0), true, Lang::Uk).is_empty());
        // Drop to 8% -> Crit10
        assert_eq!(eng.evaluate(&mk_q(8.0), true, Lang::Uk).len(), 1);
        // Restore to 100% -> Restored toast
        assert_eq!(eng.evaluate(&mk_q(100.0), true, Lang::Uk).len(), 1);
    }
}
