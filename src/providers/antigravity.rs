use super::{AvailabilityStatus, QuotaInfo, QuotaProvider, QuotaWindow};
use crate::config::AppConfig;
use anyhow::{anyhow, Result};
use chrono::{DateTime, Datelike, Utc};
use directories::BaseDirs;
use std::path::PathBuf;

pub struct AntigravityProvider;

impl AntigravityProvider {
    pub fn new() -> Self {
        Self
    }

    fn resolve_agy_binary() -> PathBuf {
        if let Some(base) = BaseDirs::new() {
            let local_bin = base.data_local_dir().join("agy").join("bin").join("agy.exe");
            if local_bin.exists() {
                return local_bin;
            }
        }
        PathBuf::from("agy")
    }

    fn agy_working_dir() -> PathBuf {
        if let Some(dir) = AppConfig::data_dir() {
            let cwd = dir.join("agy_cwd");
            let _ = std::fs::create_dir_all(&cwd);
            return cwd;
        }
        BaseDirs::new()
            .map(|b| b.home_dir().to_path_buf())
            .unwrap_or_else(|| PathBuf::from("."))
    }
}

pub fn parse_agy_usage(output: &str) -> Result<QuotaInfo> {
    let mut gemini_5h: Option<QuotaWindow> = None;
    let mut gemini_weekly: Option<QuotaWindow> = None;
    let mut third_party_5h: Option<QuotaWindow> = None;
    let mut third_party_weekly: Option<QuotaWindow> = None;

    for line in output.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let cols: Vec<&str> = trimmed.split('\t').collect();
        if cols.len() < 3 {
            continue;
        }
        let group = cols[0].trim();
        let bucket = cols[1].trim();
        let pct_raw = cols[2].trim().trim_end_matches('%');
        let Ok(remaining) = pct_raw.parse::<f32>() else {
            continue;
        };
        let remaining = remaining.clamp(0.0, 100.0);

        let reset_at = cols
            .get(3)
            .and_then(|s| s.trim().parse::<DateTime<Utc>>().ok())
            .filter(|dt| dt.year() > 1971);

        let is_gemini = group.to_lowercase().contains("gemini");
        let is_5h = bucket.to_lowercase().contains("five hour");
        let is_weekly = bucket.to_lowercase().contains("weekly");

        if is_gemini && is_5h {
            gemini_5h = Some(QuotaWindow {
                id: "gemini_5h".to_string(),
                label: "Gemini · 5г".to_string(),
                remaining_percent: remaining,
                used_percent: (100.0 - remaining).clamp(0.0, 100.0),
                reset_at,
            });
        } else if is_gemini && is_weekly {
            gemini_weekly = Some(QuotaWindow {
                id: "gemini_weekly".to_string(),
                label: "Gemini · Тиждень".to_string(),
                remaining_percent: remaining,
                used_percent: (100.0 - remaining).clamp(0.0, 100.0),
                reset_at,
            });
        } else if !is_gemini && is_5h {
            third_party_5h = Some(QuotaWindow {
                id: "third_party_5h".to_string(),
                label: "Claude/GPT · 5г".to_string(),
                remaining_percent: remaining,
                used_percent: (100.0 - remaining).clamp(0.0, 100.0),
                reset_at,
            });
        } else if !is_gemini && is_weekly {
            third_party_weekly = Some(QuotaWindow {
                id: "third_party_weekly".to_string(),
                label: "Claude/GPT · Тиждень".to_string(),
                remaining_percent: remaining,
                used_percent: (100.0 - remaining).clamp(0.0, 100.0),
                reset_at,
            });
        }
    }

    let mut windows = Vec::new();
    if let Some(w) = gemini_5h {
        windows.push(w);
    }
    if let Some(w) = gemini_weekly {
        windows.push(w);
    }
    if let Some(w) = third_party_5h {
        if w.remaining_percent < 99.9 || w.reset_at.is_some() || windows.is_empty() {
            windows.push(w);
        }
    }
    if let Some(w) = third_party_weekly {
        if w.remaining_percent < 99.9 || w.reset_at.is_some() || windows.is_empty() {
            windows.push(w);
        }
    }

    if windows.is_empty() {
        return Err(anyhow!("Не вдалося розпарсити квоти з agy /usage"));
    }

    let exhausted = windows.iter().any(|w| w.remaining_percent <= 0.01);

    Ok(QuotaInfo {
        id: "antigravity".to_string(),
        short_name: "AGY".to_string(),
        provider_name: "Antigravity".to_string(),
        plan: None,
        windows,
        last_updated: Utc::now(),
        data_source: "agy -p \"/usage\"".to_string(),
        status: if exhausted {
            AvailabilityStatus::Exhausted
        } else {
            AvailabilityStatus::Connected
        },
        status_note: None,
    })
}

struct CmdOutput {
    success: bool,
    stdout: String,
    stderr: String,
}

/// Runs `agy.exe` on a hidden Win32 Desktop (`QuotraHiddenDesk`) so neither `agy.exe`
/// nor ANY child console process it spawns (MCP servers, git, etc.) can ever flash on screen.
#[cfg(windows)]
fn run_agy_hidden(bin: &PathBuf, cwd: &PathBuf) -> Result<CmdOutput> {
    use std::ffi::c_void;
    use windows::core::{PCWSTR, PWSTR};
    use windows::Win32::Foundation::{
        CloseHandle, SetHandleInformation, HANDLE, HANDLE_FLAG_INHERIT, INVALID_HANDLE_VALUE,
    };
    use windows::Win32::Security::SECURITY_ATTRIBUTES;
    use windows::Win32::Storage::FileSystem::{
        CreateFileW, FILE_GENERIC_READ, FILE_SHARE_READ, FILE_SHARE_WRITE, OPEN_EXISTING,
    };
    use windows::Win32::System::Pipes::CreatePipe;
    use windows::Win32::System::StationsAndDesktops::{CloseDesktop, CreateDesktopW, OpenDesktopW};
    use windows::Win32::System::Threading::{
        CreateProcessW, GetExitCodeProcess, TerminateProcess, WaitForSingleObject,
        CREATE_NO_WINDOW, CREATE_UNICODE_ENVIRONMENT, DETACHED_PROCESS, PROCESS_INFORMATION,
        STARTF_USESHOWWINDOW, STARTF_USESTDHANDLES, STARTUPINFOW,
    };
    use windows::Win32::UI::WindowsAndMessaging::SW_HIDE;

    fn wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(std::iter::once(0)).collect()
    }

    let mut env_pairs: Vec<(String, String)> = std::env::vars()
        .filter(|(k, _)| !k.eq_ignore_ascii_case("CI"))
        .collect();
    env_pairs.push(("CI".to_string(), "true".to_string()));
    env_pairs.sort_by(|a, b| a.0.to_lowercase().cmp(&b.0.to_lowercase()));
    let mut env_block: Vec<u16> = Vec::new();
    for (k, v) in env_pairs {
        env_block.extend(format!("{}={}", k, v).encode_utf16());
        env_block.push(0);
    }
    env_block.push(0);

    unsafe {
        let desk_name = wide("QuotraHiddenDesk");
        // Minimal non-admin rights: DESKTOP_READOBJECTS | DESKTOP_CREATEWINDOW | DESKTOP_WRITEOBJECTS
        let desk_access: u32 = 0x0001 | 0x0002 | 0x0080;
        let hdesk = OpenDesktopW(PCWSTR(desk_name.as_ptr()), Default::default(), false, desk_access)
            .ok()
            .or_else(|| {
                CreateDesktopW(
                    PCWSTR(desk_name.as_ptr()),
                    PCWSTR::null(),
                    None,
                    Default::default(),
                    desk_access,
                    None,
                )
                .ok()
            });

        let sa = SECURITY_ATTRIBUTES {
            nLength: std::mem::size_of::<SECURITY_ATTRIBUTES>() as u32,
            lpSecurityDescriptor: std::ptr::null_mut(),
            bInheritHandle: true.into(),
        };

        let mut out_read = HANDLE::default();
        let mut out_write = HANDLE::default();
        CreatePipe(&mut out_read, &mut out_write, Some(&sa), 0)
            .map_err(|e| anyhow!("CreatePipe stdout: {}", e))?;
        let _ = SetHandleInformation(out_read, HANDLE_FLAG_INHERIT.0, Default::default());

        let mut err_read = HANDLE::default();
        let mut err_write = HANDLE::default();
        CreatePipe(&mut err_read, &mut err_write, Some(&sa), 0)
            .map_err(|e| anyhow!("CreatePipe stderr: {}", e))?;
        let _ = SetHandleInformation(err_read, HANDLE_FLAG_INHERIT.0, Default::default());

        let nul_name = wide("NUL");
        let nul_in = CreateFileW(
            PCWSTR(nul_name.as_ptr()),
            FILE_GENERIC_READ.0,
            FILE_SHARE_READ | FILE_SHARE_WRITE,
            Some(&sa),
            OPEN_EXISTING,
            Default::default(),
            None,
        )
        .unwrap_or(INVALID_HANDLE_VALUE);

        let mut lp_desk_buf = wide("WinSta0\\QuotraHiddenDesk");
        let mut si = STARTUPINFOW {
            cb: std::mem::size_of::<STARTUPINFOW>() as u32,
            dwFlags: STARTF_USESTDHANDLES | STARTF_USESHOWWINDOW,
            wShowWindow: SW_HIDE.0 as u16,
            hStdInput: nul_in,
            hStdOutput: out_write,
            hStdError: err_write,
            ..Default::default()
        };
        if hdesk.is_some() {
            si.lpDesktop = PWSTR(lp_desk_buf.as_mut_ptr());
        }

        let mut cmd_line = wide(&format!(
            "\"{}\" -p \"/usage\" --print-timeout 15s",
            bin.display()
        ));
        let cwd_w = wide(&cwd.to_string_lossy());
        let mut pi = PROCESS_INFORMATION::default();

        let created = CreateProcessW(
            PCWSTR::null(),
            PWSTR(cmd_line.as_mut_ptr()),
            None,
            None,
            true,
            CREATE_NO_WINDOW | DETACHED_PROCESS | CREATE_UNICODE_ENVIRONMENT,
            Some(env_block.as_ptr() as *const c_void),
            PCWSTR(cwd_w.as_ptr()),
            &si,
            &mut pi,
        );

        let _ = CloseHandle(out_write);
        let _ = CloseHandle(err_write);
        if nul_in != INVALID_HANDLE_VALUE {
            let _ = CloseHandle(nul_in);
        }

        if let Err(e) = created {
            let _ = CloseHandle(out_read);
            let _ = CloseHandle(err_read);
            if let Some(hd) = hdesk {
                let _ = CloseDesktop(hd);
            }
            return Err(anyhow!("CreateProcessW agy failed: {}", e));
        }

        let out_raw = out_read.0 as isize;
        let err_raw = err_read.0 as isize;

        let t_out = std::thread::spawn(move || read_pipe_all(out_raw));
        let t_err = std::thread::spawn(move || read_pipe_all(err_raw));

        let wait_res = WaitForSingleObject(pi.hProcess, 18_000);
        if wait_res.0 != 0 {
            let _ = TerminateProcess(pi.hProcess, 1);
        }

        let mut exit_code: u32 = 1;
        let _ = GetExitCodeProcess(pi.hProcess, &mut exit_code);
        let _ = CloseHandle(pi.hProcess);
        let _ = CloseHandle(pi.hThread);

        let stdout = t_out.join().unwrap_or_default();
        let stderr = t_err.join().unwrap_or_default();

        if let Some(hd) = hdesk {
            let _ = CloseDesktop(hd);
        }

        Ok(CmdOutput {
            success: exit_code == 0,
            stdout,
            stderr,
        })
    }
}

#[cfg(windows)]
fn read_pipe_all(handle_raw: isize) -> String {
    use std::ffi::c_void;
    use windows::Win32::Foundation::{CloseHandle, HANDLE};
    use windows::Win32::Storage::FileSystem::ReadFile;

    let h = HANDLE(handle_raw as *mut c_void);
    let mut acc = Vec::new();
    let mut buf = [0u8; 4096];
    unsafe {
        loop {
            let mut read: u32 = 0;
            if ReadFile(h, Some(&mut buf), Some(&mut read), None).is_err() || read == 0 {
                break;
            }
            acc.extend_from_slice(&buf[..read as usize]);
        }
        let _ = CloseHandle(h);
    }
    String::from_utf8_lossy(&acc).into_owned()
}

#[cfg(not(windows))]
fn run_agy_hidden(bin: &PathBuf, cwd: &PathBuf) -> Result<CmdOutput> {
    let out = std::process::Command::new(bin)
        .args(["-p", "/usage", "--print-timeout", "15s"])
        .current_dir(cwd)
        .env("CI", "true")
        .output()?;
    Ok(CmdOutput {
        success: out.status.success(),
        stdout: String::from_utf8_lossy(&out.stdout).into_owned(),
        stderr: String::from_utf8_lossy(&out.stderr).into_owned(),
    })
}

impl QuotaProvider for AntigravityProvider {
    fn id(&self) -> &str {
        "antigravity"
    }

    fn short_name(&self) -> &str {
        "AGY"
    }

    fn name(&self) -> &str {
        "Antigravity"
    }

    fn data_source(&self) -> &str {
        "agy -p \"/usage\""
    }

    fn fetch_quota(
        &self,
    ) -> std::pin::Pin<Box<dyn std::future::Future<Output = Result<QuotaInfo>> + Send + '_>> {
        Box::pin(async move {
            let bin = Self::resolve_agy_binary();
            let cwd = Self::agy_working_dir();

            let output = tokio::task::spawn_blocking(move || run_agy_hidden(&bin, &cwd))
                .await
                .map_err(|e| anyhow!("Помилка запуску agy: {}", e))?;

            match output {
                Ok(out) if out.success => parse_agy_usage(&out.stdout),
                Ok(out) => {
                    let first_line = out.stderr.lines().next().unwrap_or("").trim();
                    if first_line.to_lowercase().contains("authentication")
                        || first_line.to_lowercase().contains("log in")
                    {
                        return Ok(QuotaInfo {
                            id: self.id().to_string(),
                            short_name: self.short_name().to_string(),
                            provider_name: self.name().to_string(),
                            plan: None,
                            windows: Vec::new(),
                            last_updated: Utc::now(),
                            data_source: self.data_source().to_string(),
                            status: AvailabilityStatus::AuthRequired,
                            status_note: Some("Запустіть `agy` у терміналі для входу".to_string()),
                        });
                    }
                    Err(anyhow!(
                        "{}",
                        if first_line.is_empty() {
                            "agy повернув помилку"
                        } else {
                            first_line
                        }
                    ))
                }
                Err(_) => Ok(QuotaInfo {
                    id: self.id().to_string(),
                    short_name: self.short_name().to_string(),
                    provider_name: self.name().to_string(),
                    plan: None,
                    windows: Vec::new(),
                    last_updated: Utc::now(),
                    data_source: self.data_source().to_string(),
                    status: AvailabilityStatus::Disconnected,
                    status_note: Some("Antigravity CLI (agy) не знайдено".to_string()),
                }),
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_agy_usage() {
        let sample = "\
Gemini Models\tWeekly Limit Remaining\t48%\t2026-12-21T22:22:10Z
Gemini Models\tFive Hour Limit Remaining\t30%\t2026-12-16T01:29:16Z
Claude and GPT models\tWeekly Limit Remaining\t100%\t1970-01-01T00:00:00Z
Claude and GPT models\tFive Hour Limit Remaining\t100%\t1970-01-01T00:00:00Z
";
        let info = parse_agy_usage(sample).unwrap();
        assert_eq!(info.provider_name, "Antigravity");
        assert_eq!(info.status, AvailabilityStatus::Connected);
        assert_eq!(info.windows.len(), 2);
        assert_eq!(info.windows[0].label, "Gemini · 5г");
        assert_eq!(info.windows[0].remaining_percent, 30.0);
        assert!(info.windows[0].reset_at.is_some());
        assert_eq!(info.windows[1].label, "Gemini · Тиждень");
        assert_eq!(info.windows[1].remaining_percent, 48.0);
    }
}
