use super::{AvailabilityStatus, QuotaInfo, QuotaProvider, QuotaWindow};
use crate::config::AppConfig;
use anyhow::{anyhow, Result};
use chrono::{DateTime, Datelike, Utc};
use directories::BaseDirs;
use std::path::PathBuf;

#[derive(Default)]
pub struct AntigravityProvider;

impl AntigravityProvider {
    pub fn new() -> Self {
        Self
    }

    fn resolve_agy_binary() -> PathBuf {
        if let Some(base) = BaseDirs::new() {
            let local_bin = base
                .data_local_dir()
                .join("agy")
                .join("bin")
                .join("agy.exe");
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

pub fn strip_ansi_codes(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut chars = input.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\x1b' {
            match chars.peek().copied() {
                Some('[') => {
                    chars.next();
                    // CSI sequence: ends with byte in 0x40..=0x7E
                    for ch in chars.by_ref() {
                        if ('@'..='~').contains(&ch) {
                            break;
                        }
                    }
                }
                Some(']') => {
                    chars.next();
                    // OSC sequence: ends with BEL (\x07) or ST (\x1b\\)
                    while let Some(ch) = chars.next() {
                        if ch == '\x07' {
                            break;
                        }
                        if ch == '\x1b' && chars.peek() == Some(&'\\') {
                            chars.next();
                            break;
                        }
                    }
                }
                Some(_) => {
                    chars.next();
                }
                None => {}
            }
        } else if c != '\r' {
            out.push(c);
        }
    }
    out
}

fn split_usage_cols(line: &str) -> Vec<&str> {
    let tab_cols: Vec<&str> = line
        .split('\t')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .collect();
    if tab_cols.len() >= 3 {
        return tab_cols;
    }
    // ConPTY may expand tabs into 2+ spaces: split on runs of >= 2 spaces
    let mut cols = Vec::new();
    let mut start = 0usize;
    let bytes = line.as_bytes();
    let mut i = 0usize;
    while i < bytes.len() {
        if bytes[i] == b' ' && i + 1 < bytes.len() && bytes[i + 1] == b' ' {
            let part = line[start..i].trim();
            if !part.is_empty() {
                cols.push(part);
            }
            while i < bytes.len() && bytes[i] == b' ' {
                i += 1;
            }
            start = i;
        } else {
            i += 1;
        }
    }
    if start < line.len() {
        let part = line[start..].trim();
        if !part.is_empty() {
            cols.push(part);
        }
    }
    cols
}

pub fn parse_agy_usage(output: &str) -> Result<QuotaInfo> {
    let clean = strip_ansi_codes(output);
    let mut gemini_5h: Option<QuotaWindow> = None;
    let mut gemini_weekly: Option<QuotaWindow> = None;
    let mut third_party_5h: Option<QuotaWindow> = None;
    let mut third_party_weekly: Option<QuotaWindow> = None;

    for line in clean.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let cols = split_usage_cols(trimmed);
        if cols.len() < 3 {
            continue;
        }
        let group = cols[0].trim();
        let bucket = cols[1].trim();
        let Some(pct_raw) = cols[2].trim().strip_suffix('%') else {
            continue;
        };
        let Ok(remaining) = pct_raw.parse::<f32>() else {
            continue;
        };
        if !remaining.is_finite() || !(0.0..=100.0).contains(&remaining) {
            continue;
        }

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
        account_scope: None,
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

// A read-only quota probe must not start agy's independent updater.
// Restrict this to the child environment, including on manual refresh.
const NO_AGY_UPDATE: &str = "AGY_CLI_DISABLE_AUTO_UPDATE";

#[cfg(any(windows, test))]
fn quota_environment(mut vars: Vec<(String, String)>) -> Vec<(String, String)> {
    let overrides = [("CI", "true"), ("NO_COLOR", "1"), (NO_AGY_UPDATE, "true")];
    vars.retain(|(name, _)| {
        !overrides
            .iter()
            .any(|(key, _)| name.eq_ignore_ascii_case(key))
    });
    vars.extend(overrides.map(|(k, v)| (k.to_owned(), v.to_owned())));
    vars.sort_by_key(|(key, _)| key.to_lowercase());
    vars
}

/// Attach the CLI to ConPTY. A child that explicitly creates its own window may still show it.
#[cfg(windows)]
fn run_agy_hidden(
    bin: &std::path::Path,
    cwd: &std::path::Path,
    _stop: &std::sync::atomic::AtomicBool,
) -> Result<CmdOutput> {
    let cmd_line_str = format!("\"{}\" -p \"/usage\" --print-timeout 15s", bin.display());
    run_cancellable(&cmd_line_str, cwd, 18_000, _stop)
}

#[cfg(all(windows, test))]
fn run_conpty_command(
    cmd_line_str: &str,
    cwd: &std::path::Path,
    timeout_ms: u32,
) -> Result<CmdOutput> {
    run_cancellable(cmd_line_str, cwd, timeout_ms, &false.into())
}
#[cfg(windows)]
fn run_cancellable(
    cmd_line_str: &str,
    cwd: &std::path::Path,
    timeout_ms: u32,
    stop: &std::sync::atomic::AtomicBool,
) -> Result<CmdOutput> {
    if stop.load(std::sync::atomic::Ordering::Acquire) {
        return Err(anyhow!("Cancelled"));
    }
    use std::ffi::c_void;
    use windows::core::{PCWSTR, PWSTR};
    use windows::Win32::Foundation::{CloseHandle, HANDLE};
    use windows::Win32::System::Console::{ClosePseudoConsole, CreatePseudoConsole, COORD, HPCON};
    use windows::Win32::System::JobObjects::{
        CreateJobObjectW, JobObjectExtendedLimitInformation, SetInformationJobObject,
        JOBOBJECT_EXTENDED_LIMIT_INFORMATION, JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
    };
    use windows::Win32::System::Pipes::CreatePipe;
    use windows::Win32::System::Threading::{
        CreateProcessW, DeleteProcThreadAttributeList, GetExitCodeProcess,
        InitializeProcThreadAttributeList, TerminateProcess, UpdateProcThreadAttribute,
        WaitForSingleObject, CREATE_UNICODE_ENVIRONMENT, EXTENDED_STARTUPINFO_PRESENT,
        LPPROC_THREAD_ATTRIBUTE_LIST, PROCESS_INFORMATION, PROC_THREAD_ATTRIBUTE_JOB_LIST,
        PROC_THREAD_ATTRIBUTE_PSEUDOCONSOLE, STARTF_USESTDHANDLES, STARTUPINFOEXW,
    };

    fn wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(std::iter::once(0)).collect()
    }

    let env_pairs = quota_environment(std::env::vars().collect());
    let mut env_block: Vec<u16> = Vec::new();
    for (k, v) in env_pairs {
        env_block.extend(format!("{}={}", k, v).encode_utf16());
        env_block.push(0);
    }
    env_block.push(0);

    // SAFETY: command, environment, job array and attribute storage remain live
    // through CreateProcessW. Pipe ownership transfers to the reader only on
    // successful launch. The owned job drops before joining that reader.
    unsafe {
        // Attach at process creation so even the first grandchild is in the job.
        let job = windows::core::Owned::new(CreateJobObjectW(None, PCWSTR::null())?);
        let mut info = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
        info.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
        SetInformationJobObject(
            *job,
            JobObjectExtendedLimitInformation,
            &info as *const _ as *const c_void,
            std::mem::size_of_val(&info) as u32,
        )?;
        let jobs = [*job];

        let mut pty_in_read = HANDLE::default();
        let mut pty_in_write = HANDLE::default();
        CreatePipe(&mut pty_in_read, &mut pty_in_write, None, 0)
            .map_err(|e| anyhow!("CreatePipe pty_in: {}", e))?;

        let mut pty_out_read = HANDLE::default();
        let mut pty_out_write = HANDLE::default();
        if let Err(e) = CreatePipe(&mut pty_out_read, &mut pty_out_write, None, 0) {
            let _ = CloseHandle(pty_in_read);
            let _ = CloseHandle(pty_in_write);
            return Err(anyhow!("CreatePipe pty_out: {}", e));
        }

        let hpcon =
            match CreatePseudoConsole(COORD { X: 240, Y: 40 }, pty_in_read, pty_out_write, 0) {
                Ok(h) => h,
                Err(e) => {
                    let _ = CloseHandle(pty_in_read);
                    let _ = CloseHandle(pty_in_write);
                    let _ = CloseHandle(pty_out_read);
                    let _ = CloseHandle(pty_out_write);
                    return Err(anyhow!("CreatePseudoConsole: {}", e));
                }
            };

        // Pseudo-console owns duplicates of these ends now
        let _ = CloseHandle(pty_in_read);
        let _ = CloseHandle(pty_out_write);

        let mut attr_size: usize = 0;
        let _ = InitializeProcThreadAttributeList(
            LPPROC_THREAD_ATTRIBUTE_LIST::default(),
            2,
            0,
            &mut attr_size,
        );
        let mut attr_buf = vec![0u8; attr_size.max(64)];
        let attr_list = LPPROC_THREAD_ATTRIBUTE_LIST(attr_buf.as_mut_ptr() as *mut c_void);
        if let Err(e) = InitializeProcThreadAttributeList(attr_list, 2, 0, &mut attr_size) {
            ClosePseudoConsole(hpcon);
            let _ = CloseHandle(pty_in_write);
            let _ = CloseHandle(pty_out_read);
            return Err(anyhow!("InitializeProcThreadAttributeList: {}", e));
        }

        if let Err(e) = UpdateProcThreadAttribute(
            attr_list,
            0,
            PROC_THREAD_ATTRIBUTE_PSEUDOCONSOLE as usize,
            Some(hpcon.0 as *const c_void),
            std::mem::size_of::<HPCON>(),
            None,
            None,
        )
        .and_then(|_| {
            UpdateProcThreadAttribute(
                attr_list,
                0,
                PROC_THREAD_ATTRIBUTE_JOB_LIST as usize,
                Some(jobs.as_ptr().cast()),
                std::mem::size_of_val(&jobs),
                None,
                None,
            )
        }) {
            DeleteProcThreadAttributeList(attr_list);
            ClosePseudoConsole(hpcon);
            let _ = CloseHandle(pty_in_write);
            let _ = CloseHandle(pty_out_read);
            return Err(anyhow!("UpdateProcThreadAttribute: {}", e));
        }

        let mut si_ex = STARTUPINFOEXW::default();
        si_ex.StartupInfo.cb = std::mem::size_of::<STARTUPINFOEXW>() as u32;
        // Leave hStd* null for ConPTY. Without this flag a redirected parent
        // can receive CLI output instead of the pseudoconsole reader.
        si_ex.StartupInfo.dwFlags = STARTF_USESTDHANDLES;
        si_ex.lpAttributeList = attr_list;

        let mut cmd_line = wide(cmd_line_str);
        let cwd_w = wide(&cwd.to_string_lossy());
        let mut pi = PROCESS_INFORMATION::default();

        let created = CreateProcessW(
            PCWSTR::null(),
            PWSTR(cmd_line.as_mut_ptr()),
            None,
            None,
            false,
            EXTENDED_STARTUPINFO_PRESENT | CREATE_UNICODE_ENVIRONMENT,
            Some(env_block.as_ptr() as *const c_void),
            PCWSTR(cwd_w.as_ptr()),
            &si_ex.StartupInfo,
            &mut pi,
        );

        DeleteProcThreadAttributeList(attr_list);

        if let Err(e) = created {
            ClosePseudoConsole(hpcon);
            let _ = CloseHandle(pty_in_write);
            let _ = CloseHandle(pty_out_read);
            return Err(anyhow!("CreateProcessW ConPTY failed: {}", e));
        }

        let out_raw = pty_out_read.0 as isize;
        let t_out = std::thread::spawn(move || read_pipe_all(out_raw));

        let started = std::time::Instant::now();
        let wait_res = loop {
            let elapsed = started.elapsed().as_millis();
            if stop.load(std::sync::atomic::Ordering::Acquire) || elapsed >= u128::from(timeout_ms)
            {
                break windows::Win32::Foundation::WAIT_TIMEOUT;
            }
            let state = WaitForSingleObject(pi.hProcess, (timeout_ms - elapsed as u32).min(100));
            if state != windows::Win32::Foundation::WAIT_TIMEOUT {
                break state;
            }
        };
        let mut exit_code = 1;
        let completed = wait_res.0 == 0;
        let status = if completed {
            GetExitCodeProcess(pi.hProcess, &mut exit_code)
        } else {
            TerminateProcess(pi.hProcess, 1)
        };
        drop(job);
        let stopped = completed || WaitForSingleObject(pi.hProcess, 2_000).0 == 0;
        let _ = CloseHandle(pi.hProcess);
        let _ = CloseHandle(pi.hThread);

        // Closing the pseudo-console sends EOF to `pty_out_read` so `t_out` finishes immediately
        ClosePseudoConsole(hpcon);
        let _ = CloseHandle(pty_in_write);

        let raw_stdout = t_out.join().map_err(|_| anyhow!("ConPTY reader failed"))?;
        status?;
        if !stopped || (!completed && wait_res != windows::Win32::Foundation::WAIT_TIMEOUT) {
            return Err(anyhow!("ConPTY process wait failed"));
        }
        let stdout = strip_ansi_codes(&raw_stdout);

        Ok(CmdOutput {
            success: completed && exit_code == 0,
            stdout,
            stderr: String::new(),
        })
    }
}

#[cfg(windows)]
fn read_pipe_all(handle_raw: isize) -> String {
    use std::ffi::c_void;
    use windows::Win32::Foundation::{CloseHandle, HANDLE};
    use windows::Win32::Storage::FileSystem::ReadFile;

    const MAX_STDOUT_BYTES: usize = 512 * 1024;
    let h = HANDLE(handle_raw as *mut c_void);
    let mut acc = Vec::new();
    let mut buf = [0u8; 4096];
    // SAFETY: this thread owns the pipe read end and closes it after draining.
    unsafe {
        loop {
            let mut read: u32 = 0;
            if ReadFile(h, Some(&mut buf), Some(&mut read), None).is_err() || read == 0 {
                break;
            }
            if acc.len() < MAX_STDOUT_BYTES {
                let take = (read as usize).min(MAX_STDOUT_BYTES - acc.len());
                acc.extend_from_slice(&buf[..take]);
            }
        }
        let _ = CloseHandle(h);
    }
    String::from_utf8_lossy(&acc).into_owned()
}

#[cfg(not(windows))]
fn run_agy_hidden(
    bin: &std::path::Path,
    cwd: &std::path::Path,
    _stop: &std::sync::atomic::AtomicBool,
) -> Result<CmdOutput> {
    let out = std::process::Command::new(bin)
        .args(["-p", "/usage", "--print-timeout", "15s"])
        .current_dir(cwd)
        .env("CI", "true")
        .env(NO_AGY_UPDATE, "true")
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

            // Dropping the async future cannot abort a running blocking task.
            // Signal the native wait loop so its normal job and pipe cleanup runs.
            struct Cancel(std::sync::Arc<std::sync::atomic::AtomicBool>);
            impl Drop for Cancel {
                fn drop(&mut self) {
                    self.0.store(true, std::sync::atomic::Ordering::Release);
                }
            }
            let cancel = Cancel(Default::default());
            let stop = cancel.0.clone();
            let output = tokio::task::spawn_blocking(move || run_agy_hidden(&bin, &cwd, &stop))
                .await
                .map_err(|e| anyhow!("Помилка запуску agy: {}", e))?;

            match output {
                Ok(out) if out.success => parse_agy_usage(&out.stdout),
                Ok(out) => {
                    // ConPTY on Windows merges stderr into stdout, so inspect both streams.
                    let combined = if out.stderr.trim().is_empty() {
                        &out.stdout
                    } else {
                        &out.stderr
                    };
                    let lower_all = combined.to_ascii_lowercase();
                    if lower_all.contains("authentication")
                        || lower_all.contains("log in")
                        || lower_all.contains("unauthorized")
                    {
                        return Ok(QuotaInfo {
                            account_scope: None,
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
                    // CLI diagnostics can contain account names, paths or tokens.
                    Err(anyhow!("agy повернув помилку"))
                }
                Err(_) => Ok(QuotaInfo {
                    account_scope: None,
                    id: self.id().to_string(),
                    short_name: self.short_name().to_string(),
                    provider_name: self.name().to_string(),
                    plan: None,
                    windows: Vec::new(),
                    last_updated: Utc::now(),
                    data_source: self.data_source().to_string(),
                    status: AvailabilityStatus::Disconnected,
                    status_note: Some("Не вдалося запустити Antigravity CLI (agy)".to_string()),
                }),
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quota_environment_overrides_inherited_updater_flags_once() {
        let vars = quota_environment(vec![
            ("Path".into(), "preserved".into()),
            (NO_AGY_UPDATE.to_lowercase(), "false".into()),
            (NO_AGY_UPDATE.into(), "0".into()),
            ("ci".into(), "false".into()),
            ("No_Color".into(), "0".into()),
        ]);
        assert_eq!(
            vars,
            [
                (NO_AGY_UPDATE, "true"),
                ("CI", "true"),
                ("NO_COLOR", "1"),
                ("Path", "preserved")
            ]
            .map(|(k, v)| (k.to_owned(), v.to_owned()))
        );
    }

    #[cfg(windows)]
    #[test]
    fn conpty_child_receives_updater_opt_out() {
        let out = run_conpty_command(
            "cmd.exe /d /c set AGY_CLI_DISABLE_AUTO_UPDATE",
            std::path::Path::new("."),
            5000,
        )
        .unwrap();
        assert!(out.success && out.stdout.contains("AGY_CLI_DISABLE_AUTO_UPDATE=true"));
    }

    #[test]
    fn missing_percentage_is_not_a_reset_number() {
        assert!(parse_agy_usage("Gemini Models\tFive Hour Limit Remaining\t\t42").is_err());
    }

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

    #[test]
    fn test_parse_agy_usage_ansi_and_spaces_conpty() {
        let sample = "\x1b[32mGemini Models  Five Hour Limit Remaining  74%  2026-12-21T20:00:00Z\x1b[0m\r\n";
        let info = parse_agy_usage(sample).unwrap();
        assert_eq!(info.status, AvailabilityStatus::Connected);
        assert_eq!(info.windows.len(), 1);
        assert_eq!(info.windows[0].remaining_percent, 74.0);
        assert!(info.primary_5h_window().is_some());
    }

    #[test]
    fn test_parse_agy_usage_empty_invalid_and_partial() {
        assert!(parse_agy_usage("").is_err());
        assert!(parse_agy_usage("unexpected error output\nno tabs here").is_err());

        let partial = "Gemini Models\tFive Hour Limit Remaining\t150%\t2026-12-21T20:00:00Z\nGemini Models\tWeekly Limit Remaining\t40%\t2026-12-25T20:00:00Z\n";
        let info = parse_agy_usage(partial).unwrap();
        assert_eq!(info.windows.len(), 1);
        assert_eq!(info.windows[0].id, "gemini_weekly");
        assert!(info.primary_5h_window().is_none()); // Weekly is NOT substituted for missing 5h
        assert!(info.weekly_window().is_some());
    }

    #[cfg(windows)]
    #[test]
    fn child_exit_closes_job_with_live_descendant() {
        use windows::Win32::System::Threading::{
            OpenProcess, WaitForSingleObject, PROCESS_SYNCHRONIZE,
        };
        let out = run_conpty_command(
            r#"powershell.exe -NoProfile -NonInteractive -Command "$s=New-Object Diagnostics.ProcessStartInfo; $s.FileName='ping.exe'; $s.Arguments='-n 20 127.0.0.1'; $s.UseShellExecute=$false; $s.CreateNoWindow=$true; $p=[Diagnostics.Process]::Start($s); Write-Output ('PID='+$p.Id); Start-Sleep -Milliseconds 200""#,
            &std::env::temp_dir(),
            8000,
        ).unwrap();
        assert!(out.success);
        let pid = out
            .stdout
            .split("PID=")
            .nth(1)
            .unwrap()
            .trim()
            .split(|c: char| !c.is_ascii_digit())
            .next()
            .unwrap()
            .parse::<u32>()
            .unwrap();
        // SAFETY: only a successful OpenProcess result is transferred to Owned.
        unsafe {
            match OpenProcess(PROCESS_SYNCHRONIZE, false, pid) {
                Ok(handle) => {
                    let child = windows::core::Owned::new(handle);
                    assert_eq!(WaitForSingleObject(*child, 2000).0, 0);
                }
                Err(error) => assert_eq!(error.code(), windows::core::HRESULT::from_win32(87)),
            }
        }
    }

    #[cfg(windows)]
    #[test]
    fn cancellation_closes_active_job_before_deadline() {
        let flag = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        let sender = flag.clone();
        let worker = std::thread::spawn(move || {
            std::thread::sleep(std::time::Duration::from_millis(300));
            sender.store(true, std::sync::atomic::Ordering::Release);
        });
        let started = std::time::Instant::now();
        let out = run_cancellable(
            "cmd.exe /d /c ping -n 20 127.0.0.1 >nul",
            &std::env::temp_dir(),
            15000,
            &flag,
        );
        worker.join().unwrap();
        assert!(!out.unwrap().success);
        assert!(started.elapsed() < std::time::Duration::from_secs(6));
    }
    #[cfg(windows)]
    #[test]
    fn test_conpty_mock_child_lifecycle_and_512k_cap() {
        let cwd = std::env::temp_dir();

        // 1. Successful execution
        let ok = run_conpty_command("cmd.exe /d /c echo QUOTRA_MOCK_OK", &cwd, 8_000).unwrap();
        assert!(ok.success, "expected success, got stdout={:?}", ok.stdout);
        assert!(ok.stdout.contains("QUOTRA_MOCK_OK"));

        // 2. Empty output
        let empty = run_conpty_command("cmd.exe /d /c rem", &cwd, 8_000).unwrap();
        assert!(empty.success);
        assert!(parse_agy_usage(&empty.stdout).is_err());

        // 3. Non-zero exit / crash with merged stderr/stdout auth message
        let crash = run_conpty_command(
            "cmd.exe /d /c echo Authentication required 1>&2 & exit /b 2",
            &cwd,
            8_000,
        )
        .unwrap();
        assert!(!crash.success);
        assert!(crash.stdout.to_ascii_lowercase().contains("authentication"));

        // 4. Output exceeding 512 KiB must be capped cleanly without deadlocking child pipe
        let big = run_conpty_command(
            "powershell.exe -NoProfile -Command \"[Console]::Out.Write('A' * 620000)\"",
            &cwd,
            15_000,
        )
        .unwrap();
        assert!(
            big.success,
            "large stdout child should exit cleanly without pipe deadlock"
        );
        assert!(big.stdout.len() <= 512 * 1024);
        assert!(big.stdout.len() > 100 * 1024);

        // 5. Timeout on hanging child must terminate quickly via TerminateProcess + Job Object
        let t0 = std::time::Instant::now();
        let hung =
            run_conpty_command("cmd.exe /d /c ping -n 20 127.0.0.1 >nul", &cwd, 600).unwrap();
        let elapsed = t0.elapsed();
        assert!(!hung.success);
        assert!(
            elapsed < std::time::Duration::from_secs(5),
            "timeout cleanup took too long: {:?}",
            elapsed
        );
    }
}
