use serde::Deserialize;

pub const CURRENT_VERSION: &str = env!("CARGO_PKG_VERSION");
pub const RELEASES_URL: &str = "https://github.com/Kokos96/QUOTRA/releases/latest";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UpdateState {
    Idle,
    Checking,
    UpToDate,
    Available(String),
    Failed,
}

#[derive(Deserialize)]
struct GhRelease {
    tag_name: String,
}

pub async fn check_latest_release() -> UpdateState {
    let client = match reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(6))
        .user_agent(format!("QUOTRA/{}", CURRENT_VERSION))
        .build()
    {
        Ok(c) => c,
        Err(_) => return UpdateState::Failed,
    };

    let resp = match client
        .get("https://api.github.com/repos/Kokos96/QUOTRA/releases/latest")
        .send()
        .await
    {
        Ok(r) if r.status().is_success() => r,
        Ok(r) if r.status().as_u16() == 404 => return UpdateState::UpToDate,
        _ => return UpdateState::Failed,
    };

    let Ok(rel) = resp.json::<GhRelease>().await else {
        return UpdateState::Failed;
    };

    let latest = rel.tag_name.trim_start_matches('v').trim();
    if is_newer_version(latest, CURRENT_VERSION) {
        UpdateState::Available(latest.to_string())
    } else {
        UpdateState::UpToDate
    }
}

fn is_newer_version(latest: &str, current: &str) -> bool {
    let parse = |s: &str| -> Vec<u32> {
        s.split('.').filter_map(|p| p.parse::<u32>().ok()).collect()
    };
    let a = parse(latest);
    let b = parse(current);
    let n = a.len().max(b.len());
    for i in 0..n {
        let va = *a.get(i).unwrap_or(&0);
        let vb = *b.get(i).unwrap_or(&0);
        if va > vb {
            return true;
        }
        if va < vb {
            return false;
        }
    }
    false
}

#[cfg(windows)]
pub fn open_url(url_str: &str) {
    use windows::core::PCWSTR;
    use windows::Win32::Foundation::HWND;
    use windows::Win32::UI::Shell::ShellExecuteW;
    use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

    let op: Vec<u16> = "open".encode_utf16().chain(std::iter::once(0)).collect();
    let url: Vec<u16> = url_str.encode_utf16().chain(std::iter::once(0)).collect();
    unsafe {
        let _ = ShellExecuteW(
            HWND::default(),
            PCWSTR(op.as_ptr()),
            PCWSTR(url.as_ptr()),
            PCWSTR::null(),
            PCWSTR::null(),
            SW_SHOWNORMAL,
        );
    }
}

#[cfg(windows)]
pub fn open_releases_page() {
    open_url(RELEASES_URL);
}
