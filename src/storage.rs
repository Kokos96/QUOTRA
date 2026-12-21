use anyhow::{anyhow, Context, Result};
use serde::de::DeserializeOwned;
use serde::Serialize;
use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

const MAX_JSON_FILE_BYTES: u64 = 16 * 1024 * 1024; // 16 MiB safety cap
static TMP_COUNTER: AtomicU64 = AtomicU64::new(1);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LoadStatus {
    Loaded,
    Missing,
    RecoveredFromBackup,
    ResetToDefault,
}

pub struct LoadOutcome<T> {
    pub value: T,
    pub status: LoadStatus,
}

fn backup_path(path: &Path) -> PathBuf {
    let mut s = path.as_os_str().to_os_string();
    s.push(".bak");
    PathBuf::from(s)
}

fn corrupt_backup_path(path: &Path) -> PathBuf {
    let mut s = path.as_os_str().to_os_string();
    s.push(".corrupt.bak");
    PathBuf::from(s)
}

fn temp_path(path: &Path) -> PathBuf {
    let seq = TMP_COUNTER.fetch_add(1, Ordering::Relaxed);
    let pid = std::process::id();
    let mut s = path.as_os_str().to_os_string();
    s.push(format!(".tmp.{}.{}", pid, seq));
    PathBuf::from(s)
}

/// Atomically writes serialized JSON to `path` without ever deleting the original first.
/// Uses `sync_all()` + Windows `MoveFileExW(MOVEFILE_REPLACE_EXISTING | MOVEFILE_WRITE_THROUGH)`
/// (with short retries for antivirus/file locks) or POSIX `rename` on Unix.
pub fn atomic_write_json<T: Serialize>(path: &Path, value: &T, pretty: bool) -> Result<()> {
    let json = if pretty {
        serde_json::to_string_pretty(value).context("JSON serialize failed")?
    } else {
        serde_json::to_string(value).context("JSON serialize failed")?
    };

    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .with_context(|| format!("Failed to create directory {}", parent.display()))?;
    }

    // Preserve previous valid file in a single bounded `.bak` copy before replacing
    if path.exists() {
        if let Ok(meta) = fs::metadata(path) {
            if meta.len() > 0 && meta.len() <= MAX_JSON_FILE_BYTES {
                let _ = fs::copy(path, backup_path(path));
            }
        }
    }

    let tmp = temp_path(path);
    let write_res = (|| -> Result<()> {
        let mut f = File::create(&tmp)
            .with_context(|| format!("Failed to create temp file {}", tmp.display()))?;
        f.write_all(json.as_bytes())
            .with_context(|| format!("Failed to write temp file {}", tmp.display()))?;
        f.sync_all()
            .with_context(|| format!("Failed to sync temp file {}", tmp.display()))?;
        Ok(())
    })();

    if let Err(e) = write_res {
        let _ = fs::remove_file(&tmp);
        return Err(e);
    }

    if let Err(e) = atomic_replace_file(&tmp, path) {
        let _ = fs::remove_file(&tmp);
        return Err(e);
    }

    Ok(())
}

#[cfg(windows)]
fn atomic_replace_file(src: &Path, dst: &Path) -> Result<()> {
    use windows::core::PCWSTR;
    use windows::Win32::Storage::FileSystem::{
        MoveFileExW, MOVEFILE_REPLACE_EXISTING, MOVEFILE_WRITE_THROUGH,
    };

    fn wide(p: &Path) -> Vec<u16> {
        use std::os::windows::ffi::OsStrExt;
        p.as_os_str().encode_wide().chain(std::iter::once(0)).collect()
    }

    let src_w = wide(src);
    let dst_w = wide(dst);
    let flags = MOVEFILE_REPLACE_EXISTING | MOVEFILE_WRITE_THROUGH;

    let mut last_err = None;
    for attempt in 0..4 {
        let res = unsafe { MoveFileExW(PCWSTR(src_w.as_ptr()), PCWSTR(dst_w.as_ptr()), flags) };
        match res {
            Ok(()) => return Ok(()),
            Err(e) => {
                last_err = Some(e);
                if attempt < 3 {
                    std::thread::sleep(std::time::Duration::from_millis(15 * (attempt as u64 + 1)));
                }
            }
        }
    }
    Err(anyhow!(
        "MoveFileExW failed replacing {}: {:?}",
        dst.display(),
        last_err
    ))
}

#[cfg(not(windows))]
fn atomic_replace_file(src: &Path, dst: &Path) -> Result<()> {
    fs::rename(src, dst)
        .with_context(|| format!("Failed to atomically rename {} -> {}", src.display(), dst.display()))
}

fn read_and_parse_bounded<T: DeserializeOwned>(path: &Path) -> Result<T> {
    let meta = fs::metadata(path)?;
    if meta.len() == 0 {
        return Err(anyhow!("Empty JSON file"));
    }
    if meta.len() > MAX_JSON_FILE_BYTES {
        return Err(anyhow!("JSON file exceeds {} byte safety cap", MAX_JSON_FILE_BYTES));
    }
    let content = fs::read_to_string(path)?;
    let parsed: T = serde_json::from_str(&content)?;
    Ok(parsed)
}

/// Safely loads JSON from `path`. If corrupted/truncated/oversized:
/// 1. Preserves a single bounded `.corrupt.bak` copy without destroying data irreversibly.
/// 2. Attempts recovery from `.bak` (last known valid version).
/// 3. Falls back to `T::default()` without crashing.
pub fn load_json_with_recovery<T: DeserializeOwned + Default>(path: &Path) -> LoadOutcome<T> {
    if !path.exists() {
        // If main file is missing but backup exists, try recovering from backup
        let bak = backup_path(path);
        if bak.exists() {
            if let Ok(val) = read_and_parse_bounded::<T>(&bak) {
                return LoadOutcome {
                    value: val,
                    status: LoadStatus::RecoveredFromBackup,
                };
            }
        }
        return LoadOutcome {
            value: T::default(),
            status: LoadStatus::Missing,
        };
    }

    match read_and_parse_bounded::<T>(path) {
        Ok(val) => LoadOutcome {
            value: val,
            status: LoadStatus::Loaded,
        },
        Err(_) => {
            // Preserve damaged file into a single `.corrupt.bak` (bounded: never grows unboundedly)
            let _ = fs::copy(path, corrupt_backup_path(path));

            // Attempt recovery from last valid `.bak`
            let bak = backup_path(path);
            if bak.exists() {
                if let Ok(val) = read_and_parse_bounded::<T>(&bak) {
                    return LoadOutcome {
                        value: val,
                        status: LoadStatus::RecoveredFromBackup,
                    };
                }
            }

            LoadOutcome {
                value: T::default(),
                status: LoadStatus::ResetToDefault,
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde::Deserialize;

    #[derive(Debug, Default, Clone, PartialEq, Serialize, Deserialize)]
    struct DummyState {
        #[serde(default)]
        count: u32,
        #[serde(default)]
        name: String,
    }

    fn unique_test_dir(tag: &str) -> PathBuf {
        let seq = TMP_COUNTER.fetch_add(1, Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!(
            "quotra_storage_test_{}_{}_{}",
            tag,
            std::process::id(),
            seq
        ));
        let _ = fs::create_dir_all(&dir);
        dir
    }

    #[test]
    fn test_atomic_save_and_reload_leaves_no_tmp() {
        let dir = unique_test_dir("atomic");
        let path = dir.join("state.json");
        let s1 = DummyState { count: 42, name: "alpha".into() };
        atomic_write_json(&path, &s1, true).unwrap();

        let loaded = load_json_with_recovery::<DummyState>(&path);
        assert_eq!(loaded.status, LoadStatus::Loaded);
        assert_eq!(loaded.value, s1);

        // No leftover .tmp files
        let has_tmp = fs::read_dir(&dir)
            .unwrap()
            .filter_map(|e| e.ok())
            .any(|e| e.file_name().to_string_lossy().contains(".tmp."));
        assert!(!has_tmp);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn test_corrupted_json_preserves_backup_and_recovers_last_valid() {
        let dir = unique_test_dir("corrupt");
        let path = dir.join("history.json");

        let v1 = DummyState { count: 10, name: "v1".into() };
        let v2 = DummyState { count: 20, name: "v2".into() };
        atomic_write_json(&path, &v1, false).unwrap();
        atomic_write_json(&path, &v2, false).unwrap(); // creates .bak with v1

        // Corrupt main file with truncated JSON
        fs::write(&path, r#"{"count": 99, "name": "trun"#).unwrap();

        let loaded = load_json_with_recovery::<DummyState>(&path);
        assert_eq!(loaded.status, LoadStatus::RecoveredFromBackup);
        assert_eq!(loaded.value, v1);
        assert!(corrupt_backup_path(&path).exists());

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn test_empty_and_missing_file_fallback_to_default() {
        let dir = unique_test_dir("empty");
        let missing = dir.join("missing.json");
        let m = load_json_with_recovery::<DummyState>(&missing);
        assert_eq!(m.status, LoadStatus::Missing);
        assert_eq!(m.value, DummyState::default());

        let empty = dir.join("empty.json");
        fs::write(&empty, "").unwrap();
        let e = load_json_with_recovery::<DummyState>(&empty);
        assert_eq!(e.status, LoadStatus::ResetToDefault);
        assert_eq!(e.value, DummyState::default());
        assert!(corrupt_backup_path(&empty).exists());

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn test_concurrent_saves_do_not_corrupt() {
        let dir = unique_test_dir("concurrent");
        let path = dir.join("shared.json");
        let handles: Vec<_> = (0..8)
            .map(|i| {
                let p = path.clone();
                std::thread::spawn(move || {
                    for j in 0..5 {
                        let st = DummyState {
                            count: i * 10 + j,
                            name: format!("t{}_{}", i, j),
                        };
                        let _ = atomic_write_json(&p, &st, false);
                    }
                })
            })
            .collect();
        for h in handles {
            h.join().unwrap();
        }
        let loaded = load_json_with_recovery::<DummyState>(&path);
        assert_eq!(loaded.status, LoadStatus::Loaded);
        assert!(!loaded.value.name.is_empty());
        let _ = fs::remove_dir_all(&dir);
    }
}
