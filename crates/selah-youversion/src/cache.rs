//! HTTP Cache-Control compliant ephemeral disk cache for YouVersion public Bible content.
//!
//! Honors `max-age`, `Age`, `no-store`, and `private` directives so copyrighted Scripture is
//! never permanently mirrored or stored beyond publisher-authorized TTLs.

use std::path::{Path, PathBuf};

use chrono::Utc;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

#[derive(Debug, Serialize, Deserialize)]
struct CacheEntry {
    expires_at: i64,
    body: String,
}

/// Ephemeral TTL cache backed by `$XDG_CACHE_HOME/selah/yvp/`.
#[derive(Debug, Clone)]
pub struct HttpTtlCache {
    dir: PathBuf,
}

impl HttpTtlCache {
    #[must_use]
    pub fn new(dir: PathBuf) -> Self {
        Self { dir }
    }

    #[must_use]
    pub fn default_dir() -> Option<PathBuf> {
        directories::ProjectDirs::from("org", "selah", "selah").map(|d| d.cache_dir().join("yvp"))
    }

    /// Reads a cached JSON payload if present and unexpired.
    #[must_use]
    pub fn get(&self, key: &str) -> Option<String> {
        let path = self.entry_path(key);
        let raw = std::fs::read_to_string(&path).ok()?;
        let entry: CacheEntry = serde_json::from_str(&raw).ok()?;
        if Utc::now().timestamp() < entry.expires_at {
            Some(entry.body)
        } else {
            let _ = std::fs::remove_file(&path);
            None
        }
    }

    /// Stores a payload honoring HTTP `Cache-Control` and `Age` headers.
    /// Does nothing if `no-store`, `no-cache`, `private`, or `max-age=0` is set.
    pub fn put_from_headers(
        &self,
        key: &str,
        body: &str,
        cache_control: Option<&str>,
        age_secs: Option<i64>,
    ) {
        let Some(ttl) = compute_ttl_seconds(cache_control, age_secs) else {
            return;
        };
        if ttl <= 0 {
            return;
        }
        if std::fs::create_dir_all(&self.dir).is_err() {
            return;
        }
        let entry = CacheEntry {
            expires_at: Utc::now().timestamp() + ttl,
            body: body.to_string(),
        };
        if let Ok(serialized) = serde_json::to_string(&entry) {
            let path = self.entry_path(key);
            let tmp = path.with_extension("json.tmp");
            if std::fs::write(&tmp, serialized).is_ok() {
                let _ = std::fs::rename(&tmp, &path);
            }
        }
    }

    fn entry_path(&self, key: &str) -> PathBuf {
        let mut hasher = Sha256::new();
        hasher.update(key.as_bytes());
        let digest = hasher.finalize();
        let hex: String = digest.iter().map(|b| format!("{b:02x}")).collect();
        self.dir.join(format!("{hex}.json"))
    }

    /// Purges expired cache entries from disk.
    pub fn purge_expired(&self) {
        let Ok(entries) = std::fs::read_dir(&self.dir) else {
            return;
        };
        let now = Utc::now().timestamp();
        for entry in entries.flatten() {
            let path = entry.path();
            if is_expired(&path, now) {
                let _ = std::fs::remove_file(path);
            }
        }
    }
}

fn is_expired(path: &Path, now: i64) -> bool {
    let Ok(raw) = std::fs::read_to_string(path) else {
        return false;
    };
    match serde_json::from_str::<CacheEntry>(&raw) {
        Ok(entry) => now >= entry.expires_at,
        Err(_) => true,
    }
}

/// Parses `Cache-Control` and `Age` headers into a safe positive TTL in seconds.
#[must_use]
pub fn compute_ttl_seconds(cache_control: Option<&str>, age_secs: Option<i64>) -> Option<i64> {
    let cc = cache_control?.to_ascii_lowercase();
    if cc.contains("no-store") || cc.contains("no-cache") || cc.contains("private") {
        return None;
    }
    let max_age = cc.split(',').find_map(|part| {
        let trimmed = part.trim();
        trimmed
            .strip_prefix("max-age=")
            .and_then(|v| v.parse::<i64>().ok())
    })?;
    let age = age_secs.unwrap_or(0).max(0);
    let remaining = max_age.saturating_sub(age);
    // Cap at 24h defensively to stay conservative with publisher licenses.
    Some(remaining.min(86_400))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn honors_cache_control_directives() {
        assert_eq!(
            compute_ttl_seconds(Some("public, max-age=3600"), Some(600)),
            Some(3000)
        );
        assert_eq!(
            compute_ttl_seconds(Some("private, max-age=3600"), None),
            None
        );
        assert_eq!(compute_ttl_seconds(Some("no-store"), None), None);
        assert_eq!(
            compute_ttl_seconds(Some("public, max-age=0"), None),
            Some(0)
        );
    }
}
