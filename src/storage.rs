use anyhow::{anyhow, Context, Result};
use serde::de::DeserializeOwned;
use serde::Serialize;
use std::fs::{self, File};
use std::io::{Read, Write};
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
pub fn atomic_write_json<T: Serialize + DeserializeOwned>(
    path: &Path,
    value: &T,
    pretty: bool,
) -> Result<()> {
    let json = if pretty {
        serde_json::to_string_pretty(value).context("JSON serialize failed")?
    } else {
        serde_json::to_string(value).context("JSON serialize failed")?
    };

    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .with_context(|| format!("Failed to create directory {}", parent.display()))?;
    }

    if json.len() as u64 > MAX_JSON_FILE_BYTES {
        return Err(anyhow!("JSON exceeds read limit"));
    }
    // Validate the exact bytes we rotate against the expected schema.
    if let Ok((_, previous)) = read_snapshot::<T>(path) {
        // Identical snapshots (especially repeated quota history) need
        // neither a flushed temporary file nor a backup rotation.
        if previous == json {
            return Ok(());
        }
        replace_bytes(&backup_path(path), previous.as_bytes())?;
    }
    replace_bytes(path, json.as_bytes())
}

pub(crate) fn replace_bytes(path: &Path, bytes: &[u8]) -> Result<()> {
    let tmp = temp_path(path);
    let write_res = (|| -> Result<()> {
        let mut f = File::create(&tmp)
            .with_context(|| format!("Failed to create temp file {}", tmp.display()))?;
        f.write_all(bytes)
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
        p.as_os_str()
            .encode_wide()
            .chain(std::iter::once(0))
            .collect()
    }

    let src_w = wide(src);
    let dst_w = wide(dst);
    let flags = MOVEFILE_REPLACE_EXISTING | MOVEFILE_WRITE_THROUGH;

    let mut last_err = None;
    for attempt in 0..4 {
        // SAFETY: both strings are NUL terminated and live for the entire call.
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
    fs::rename(src, dst).with_context(|| {
        format!(
            "Failed to atomically rename {} -> {}",
            src.display(),
            dst.display()
        )
    })
}

fn read_and_parse_bounded<T: DeserializeOwned>(path: &Path) -> Result<T> {
    read_snapshot(path).map(|(value, _)| value)
}

fn read_snapshot<T: DeserializeOwned>(path: &Path) -> Result<(T, String)> {
    let file = File::open(path)?;
    let meta = file.metadata()?;
    if meta.len() == 0 {
        return Err(anyhow!("Empty JSON file"));
    }
    if meta.len() > MAX_JSON_FILE_BYTES {
        return Err(anyhow!(
            "JSON file exceeds {} byte safety cap",
            MAX_JSON_FILE_BYTES
        ));
    }
    let mut content = String::new();
    file.take(MAX_JSON_FILE_BYTES + 1)
        .read_to_string(&mut content)?;
    if content.len() as u64 > MAX_JSON_FILE_BYTES {
        return Err(anyhow!("JSON grew beyond read limit"));
    }
    let parsed: T = serde_json::from_str(content.trim_start_matches('\u{feff}'))?;
    Ok((parsed, content))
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
            // Preserve damaged file into a single `.corrupt.bak` only if within safety cap
            if fs::metadata(path)
                .map(|m| m.len() <= MAX_JSON_FILE_BYTES)
                .unwrap_or(false)
            {
                let _ = fs::copy(path, corrupt_backup_path(path));
            }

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
        let s1 = DummyState {
            count: 42,
            name: "alpha".into(),
        };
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

        let v1 = DummyState {
            count: 10,
            name: "v1".into(),
        };
        let v2 = DummyState {
            count: 20,
            name: "v2".into(),
        };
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

    #[test]
    fn test_1000_sequential_writes_atomic_and_clean() {
        let dir = unique_test_dir("seq1000");
        let path = dir.join("history.json");
        for i in 0..1000u32 {
            let st = DummyState {
                count: i,
                name: format!("step_{}", i),
            };
            atomic_write_json(&path, &st, false).unwrap();
        }
        let loaded = load_json_with_recovery::<DummyState>(&path);
        assert_eq!(loaded.status, LoadStatus::Loaded);
        assert_eq!(loaded.value.count, 999);
        assert_eq!(loaded.value.name, "step_999");

        let leftover_tmp = fs::read_dir(&dir)
            .unwrap()
            .filter_map(|e| e.ok())
            .filter(|e| e.file_name().to_string_lossy().contains(".tmp."))
            .count();
        assert_eq!(leftover_tmp, 0);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn wrong_schema_cannot_replace_backup() {
        let dir = unique_test_dir("schema");
        let path = dir.join("state.json");
        let good = DummyState::default();
        atomic_write_json(&backup_path(&path), &good, false).unwrap();
        fs::write(&path, "[]").unwrap();
        atomic_write_json(&path, &good, true).unwrap();
        assert_eq!(
            read_and_parse_bounded::<DummyState>(&backup_path(&path)).unwrap(),
            good
        );
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn test_corrupted_main_does_not_overwrite_valid_backup_on_save() {
        let dir = unique_test_dir("preserve_bak");
        let path = dir.join("config.json");

        let v1 = DummyState {
            count: 11,
            name: "good_v1".into(),
        };
        let v2 = DummyState {
            count: 22,
            name: "good_v2".into(),
        };
        atomic_write_json(&path, &v1, true).unwrap();
        atomic_write_json(&path, &v2, true).unwrap(); // .bak now holds v1

        // Corrupt main file
        fs::write(&path, "{broken_json").unwrap();

        // Saving a new valid state must NOT copy "{broken_json" over valid .bak
        let v3 = DummyState {
            count: 33,
            name: "good_v3".into(),
        };
        atomic_write_json(&path, &v3, true).unwrap();

        let bak_loaded = read_and_parse_bounded::<DummyState>(&backup_path(&path)).unwrap();
        assert_eq!(bak_loaded, v1);

        let main_loaded = load_json_with_recovery::<DummyState>(&path);
        assert_eq!(main_loaded.status, LoadStatus::Loaded);
        assert_eq!(main_loaded.value, v3);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn test_both_main_and_backup_corrupted_resets_to_default() {
        let dir = unique_test_dir("both_corrupt");
        let path = dir.join("state.json");
        fs::write(&path, "{bad_main").unwrap();
        fs::write(backup_path(&path), "{bad_bak").unwrap();

        let loaded = load_json_with_recovery::<DummyState>(&path);
        assert_eq!(loaded.status, LoadStatus::ResetToDefault);
        assert_eq!(loaded.value, DummyState::default());
        assert!(corrupt_backup_path(&path).exists());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn test_utf8_bom_json_loads_cleanly() {
        let dir = unique_test_dir("utf8_bom");
        let path = dir.join("config.json");
        fs::write(&path, "\u{feff}{\"count\":77,\"name\":\"bom_ok\"}").unwrap();
        let loaded = load_json_with_recovery::<DummyState>(&path);
        assert_eq!(loaded.status, LoadStatus::Loaded);
        assert_eq!(loaded.value.count, 77);
        assert_eq!(loaded.value.name, "bom_ok");
        assert!(!corrupt_backup_path(&path).exists());
        let _ = fs::remove_dir_all(&dir);
    }

    #[cfg(windows)]
    #[test]
    fn test_windows_locked_file_preserves_original_and_cleans_tmp() {
        use std::os::windows::fs::OpenOptionsExt;

        let dir = unique_test_dir("win_locked");
        let path = dir.join("locked.json");
        let v1 = DummyState {
            count: 7,
            name: "original".into(),
        };
        atomic_write_json(&path, &v1, true).unwrap();

        // Hold an exclusive lock (share_mode = 0) on the target file
        let _lock = fs::OpenOptions::new()
            .read(true)
            .write(true)
            .share_mode(0)
            .open(&path)
            .unwrap();

        let v2 = DummyState {
            count: 8,
            name: "blocked".into(),
        };
        let res = atomic_write_json(&path, &v2, true);
        assert!(
            res.is_err(),
            "Write to exclusively locked Windows file must fail cleanly"
        );

        drop(_lock);

        // Original valid file must still be completely intact, and zero .tmp files left behind
        let loaded = load_json_with_recovery::<DummyState>(&path);
        assert_eq!(loaded.status, LoadStatus::Loaded);
        assert_eq!(loaded.value, v1);

        let leftover_tmp = fs::read_dir(&dir)
            .unwrap()
            .filter_map(|e| e.ok())
            .filter(|e| e.file_name().to_string_lossy().contains(".tmp."))
            .count();
        assert_eq!(leftover_tmp, 0);
        let _ = fs::remove_dir_all(&dir);
    }
    #[test]
    fn unchanged_json_keeps_last_distinct_backup() {
        let dir = unique_test_dir("distinct");
        let path = dir.join("sample.json");
        for v in [1, 2, 2] {
            atomic_write_json(&path, &v, false).unwrap();
        }
        assert_eq!(std::fs::read_to_string(backup_path(&path)).unwrap(), "1");
        std::fs::remove_dir_all(dir).unwrap();
    }
}
