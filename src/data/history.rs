//! History log entries — `~/.shellm/history`.
//!
//! (The original Tcl/Tk secpanel used `~/.secpanel/history`.)

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::io::BufRead;

/// History category, matching the original's mode codes.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum HistCategory {
    SshConnect = 1,
    SftpConnect = 2,
    Keygen = 4,
    Keydist = 5,
    Agent = 6,
}

impl HistCategory {
    pub fn all() -> &'static [HistCategory] {
        &[
            HistCategory::SshConnect,
            HistCategory::SftpConnect,
            HistCategory::Keygen,
            HistCategory::Keydist,
            HistCategory::Agent,
        ]
    }

    pub fn code(self) -> u8 {
        self as u8
    }

    pub fn label(self) -> &'static str {
        match self {
            HistCategory::SshConnect => "SSH connect",
            HistCategory::SftpConnect => "SFTP connect",
            HistCategory::Keygen => "Keygen",
            HistCategory::Keydist => "Key distribution",
            HistCategory::Agent => "Agent",
        }
    }

    pub fn from_code(c: u8) -> Option<Self> {
        match c {
            1 => Some(HistCategory::SshConnect),
            2 => Some(HistCategory::SftpConnect),
            4 => Some(HistCategory::Keygen),
            5 => Some(HistCategory::Keydist),
            6 => Some(HistCategory::Agent),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HistoryEntry {
    pub category: HistCategory,
    pub time: DateTime<Utc>,
    pub text: String,
}

impl HistoryEntry {
    pub fn new(cat: HistCategory, text: impl Into<String>) -> Self {
        Self {
            category: cat,
            time: Utc::now(),
            text: text.into(),
        }
    }

    /// Render in the original `mode#unixtime#text` line format.
    pub fn to_line(&self) -> String {
        format!(
            "{}#{}#{}",
            self.category.code(),
            self.time.timestamp(),
            self.text
        )
    }

    /// Parse one line of the legacy history file.
    pub fn parse_line(line: &str) -> Option<Self> {
        let mut it = line.splitn(3, '#');
        let code: u8 = it.next()?.parse().ok()?;
        let ts: i64 = it.next()?.parse().ok()?;
        let text = it.next().unwrap_or("").to_string();
        Some(Self {
            category: HistCategory::from_code(code)?,
            time: DateTime::from_timestamp(ts, 0)?,
            text,
        })
    }
}

/// Append a single entry to the history file.
pub fn append(entry: &HistoryEntry) -> std::io::Result<()> {
    use std::io::Write;
    let path = crate::data::paths::history_file();
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let mut f = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)?;
    writeln!(f, "{}", entry.to_line())?;
    Ok(())
}

/// Read every entry from the history file.
pub fn read_all() -> Vec<HistoryEntry> {
    let path = crate::data::paths::history_file();
    let f = match std::fs::File::open(&path) {
        Ok(f) => f,
        Err(_) => return Vec::new(),
    };
    let mut out = Vec::new();
    for line in std::io::BufReader::new(f).lines() {
        if let Ok(s) = line {
            if let Some(e) = HistoryEntry::parse_line(&s) {
                out.push(e);
            }
        }
    }
    out
}

/// Clear entries older than `days` days for a specific category.
/// `days = 0` clears everything for that category.
pub fn clear_category(cat: HistCategory, days: u32) -> std::io::Result<()> {
    let entries = read_all();
    let cutoff = Utc::now() - chrono::Duration::days(days as i64);
    let path = crate::data::paths::history_file();
    use std::io::Write;
    let mut f = std::fs::File::create(&path)?;
    for e in entries {
        let keep = if e.category == cat {
            if days == 0 {
                false
            } else {
                e.time >= cutoff
            }
        } else {
            true
        };
        if keep {
            let _ = writeln!(f, "{}", e.to_line());
        }
    }
    Ok(())
}

/// Append a single trace entry to `~/.shellm/.runfiles/trace.log`.
pub fn append_trace(cmd: &str) -> std::io::Result<()> {
    use std::io::Write;
    let path = crate::data::paths::trace_log();
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let mut f = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)?;
    let _ = writeln!(f, "{}#{}", Utc::now().timestamp(), cmd);
    Ok(())
}

/// Read the entire trace log.
pub fn read_trace() -> String {
    std::fs::read_to_string(crate::data::paths::trace_log()).unwrap_or_default()
}
