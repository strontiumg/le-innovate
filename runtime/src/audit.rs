//! Append-only JSONL audit log and atomic JSON state persistence.

use std::collections::BTreeMap;
use std::fs::{self, File, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::error::RuntimeError;
use crate::json::JsonValue;

static TEMP_SEQ: AtomicU64 = AtomicU64::new(0);

pub fn unix_timestamp_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

pub struct AuditLog {
    path: PathBuf,
    file: File,
    run_id: String,
    event_seq: u64,
}

impl AuditLog {
    pub fn open(path: &Path, run_id: impl Into<String>) -> Result<Self, RuntimeError> {
        if let Some(parent) = path.parent() {
            if !parent.as_os_str().is_empty() {
                fs::create_dir_all(parent)?;
            }
        }
        let file = OpenOptions::new().create(true).append(true).open(path)?;
        Ok(Self {
            path: path.to_path_buf(),
            file,
            run_id: run_id.into(),
            event_seq: 0,
        })
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn record(
        &mut self,
        event: &str,
        role_id: Option<&str>,
        detail: &str,
        attempt: Option<u32>,
    ) -> Result<(), RuntimeError> {
        self.event_seq += 1;
        let mut obj = BTreeMap::new();
        obj.insert("seq".to_string(), JsonValue::Number(self.event_seq as f64));
        obj.insert(
            "timestamp_unix".to_string(),
            JsonValue::Number(unix_timestamp_secs() as f64),
        );
        obj.insert("run_id".to_string(), JsonValue::String(self.run_id.clone()));
        obj.insert("event".to_string(), JsonValue::String(event.to_string()));
        if let Some(rid) = role_id {
            obj.insert("role_id".to_string(), JsonValue::String(rid.to_string()));
        }
        if let Some(att) = attempt {
            obj.insert("attempt".to_string(), JsonValue::Number(att as f64));
        }
        obj.insert("detail".to_string(), JsonValue::String(detail.to_string()));
        let line = JsonValue::Object(obj).to_json_string();
        writeln!(self.file, "{line}")?;
        self.file.flush()?;
        Ok(())
    }
}

/// Persist JSON atomically via sibling temp file + sync + rename.
pub fn write_atomic_json(path: &Path, json: &JsonValue) -> Result<(), RuntimeError> {
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent)?;
        }
    }
    let seq = TEMP_SEQ.fetch_add(1, Ordering::Relaxed);
    let pid = std::process::id();
    let file_name = path
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("state.json");
    let tmp_path = path.with_file_name(format!(".{file_name}.{pid}.{seq}.tmp"));

    let mut body = json.to_json_string();
    body.push('\n');

    {
        let mut tmp = File::create(&tmp_path)?;
        tmp.write_all(body.as_bytes())?;
        tmp.sync_all()?;
    }
    fs::rename(&tmp_path, path)?;
    Ok(())
}
