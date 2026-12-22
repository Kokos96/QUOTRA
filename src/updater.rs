use serde::Deserialize;

pub const CURRENT_VERSION: &str = env!("CARGO_PKG_VERSION");
pub const RELEASES_URL: &str = "https://github.com/Kokos96/QUOTRA/releases";
const RELEASES_API_URL: &str = "https://api.github.com/repos/Kokos96/QUOTRA/releases?per_page=10";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UpdateState {
    Idle,
    Checking,
    UpToDate,
    NoReleases,
    RateLimited,
    Available(String),
    Failed,
}

#[derive(Deserialize)]
struct GhRelease {
    tag_name: Option<String>,
    #[serde(default)]
    draft: bool,
    #[serde(default)]
    prerelease: bool,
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
        .get(RELEASES_API_URL)
        .header("Accept", "application/vnd.github+json")
        .send()
        .await
    {
        Ok(r) => r,
        Err(_) => return UpdateState::Failed,
    };

    let status = resp.status().as_u16();
    if status == 404 {
        return UpdateState::NoReleases;
    }
    if status == 403 || status == 429 {
        return UpdateState::RateLimited;
    }
    if !(200..300).contains(&status) {
        return UpdateState::Failed;
    }

    let Ok(body) = resp.text().await else {
        return UpdateState::Failed;
    };

    parse_releases_json(&body, CURRENT_VERSION)
}

/// Pure testable parser for GitHub `/releases` JSON array.
/// Filters out drafts and prereleases; never treats empty releases as confirmed UpToDate.
pub fn parse_releases_json(json: &str, current_version: &str) -> UpdateState {
    let Ok(releases) = serde_json::from_str::<Vec<GhRelease>>(json) else {
        return UpdateState::Failed;
    };

    let mut best: Option<String> = None;
    for rel in releases {
        if rel.draft || rel.prerelease {
            continue;
        }
        let Some(tag) = rel.tag_name else { continue };
        let clean = tag.strip_prefix('v').unwrap_or(&tag);
        if parse_semver_parts(&tag).is_none() {
            continue;
        }
        match &best {
            None => best = Some(clean.to_string()),
            Some(prev) if is_newer_version(clean, prev) => best = Some(clean.to_string()),
            _ => {}
        }
    }

    let Some(latest) = best else {
        return UpdateState::NoReleases;
    };

    if is_newer_version(&latest, current_version) {
        UpdateState::Available(latest)
    } else {
        UpdateState::UpToDate
    }
}

fn parse_semver_parts(s: &str) -> Option<(u32, u32, u32)> {
    let version = s.strip_prefix('v').unwrap_or(s);
    let (core, build) = version
        .split_once('+')
        .map_or((version, None), |(v, b)| (v, Some(b)));
    if let Some(metadata) = build {
        if metadata.split('.').any(|part| {
            part.is_empty() || !part.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
        }) {
            return None;
        }
    }
    if core
        .split('.')
        .any(|n| (n.len() > 1 && n.starts_with('0')) || !n.bytes().all(|b| b.is_ascii_digit()))
    {
        return None;
    }
    let mut parts = core.split('.');
    let major = parts.next()?.parse::<u32>().ok()?;
    let minor = parts.next()?.parse::<u32>().ok()?;
    let patch = parts.next()?.parse::<u32>().ok()?;
    if parts.next().is_some() {
        return None;
    }
    Some((major, minor, patch))
}

pub fn is_newer_version(latest: &str, current: &str) -> bool {
    match (parse_semver_parts(latest), parse_semver_parts(current)) {
        (Some(a), Some(b)) => a > b,
        _ => false,
    }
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn malformed_stable_tags_are_ignored() {
        for tag in [
            "vv2.0.0",
            "v02.0.0",
            "2.0.0+",
            "2.0.0+a..b",
            "2.0.0+a+b",
            "2.0.0+x!",
        ] {
            let body = serde_json::json!([{"tag_name":tag}]).to_string();
            assert_eq!(parse_releases_json(&body, "1.0.1"), UpdateState::NoReleases);
        }
    }

    #[test]
    fn test_semver_comparison_rules() {
        assert!(is_newer_version("v1.0.1", "v1.0.0"));
        assert!(is_newer_version("v1.0.10", "v1.0.9"));
        assert!(is_newer_version("v1.10.0", "v1.9.0"));
        assert!(!is_newer_version("v1.0.1", "1.0.1"));
        assert!(!is_newer_version("1.0.1", "v1.0.1"));
        assert!(is_newer_version("v2.0.0", "v1.99.99"));
        assert!(!is_newer_version("v1.0.0", "v1.0.1"));
    }

    #[test]
    fn test_releases_empty_draft_prerelease_and_invalid() {
        assert_eq!(parse_releases_json("[]", "1.0.1"), UpdateState::NoReleases);
        assert_eq!(
            parse_releases_json(
                r#"[{"tag_name":"v2.0.0","draft":true,"prerelease":false},{"tag_name":"v2.0.0-beta.1","draft":false,"prerelease":true}]"#,
                "1.0.1"
            ),
            UpdateState::NoReleases
        );
        assert_eq!(
            parse_releases_json(
                r#"[{"tag_name":"v1.0.1","draft":false,"prerelease":false}]"#,
                "1.0.1"
            ),
            UpdateState::UpToDate
        );
        assert_eq!(
            parse_releases_json(
                r#"[{"tag_name":"v1.0.2","draft":false,"prerelease":false}]"#,
                "1.0.1"
            ),
            UpdateState::Available("1.0.2".to_string())
        );
        assert_eq!(
            parse_releases_json("{bad json", "1.0.1"),
            UpdateState::Failed
        );
    }

    #[test]
    fn test_semver_rejects_prerelease_and_bare_number_and_handles_build_metadata() {
        // Prerelease suffix in tag_name must not be treated as stable even if prerelease=false
        assert_eq!(
            parse_releases_json(
                r#"[{"tag_name":"v1.0.2-rc.1","draft":false,"prerelease":false}]"#,
                "1.0.1"
            ),
            UpdateState::NoReleases
        );
        // Bare numeric tag like "2026" must be rejected as non-SemVer
        assert_eq!(
            parse_releases_json(
                r#"[{"tag_name":"2026","draft":false,"prerelease":false}]"#,
                "1.0.1"
            ),
            UpdateState::NoReleases
        );
        // Build metadata (+build.1) is stripped cleanly
        assert_eq!(
            parse_releases_json(
                r#"[{"tag_name":"v1.0.2+build.42","draft":false,"prerelease":false}]"#,
                "1.0.1"
            ),
            UpdateState::Available("1.0.2+build.42".to_string())
        );
    }
}
