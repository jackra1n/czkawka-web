use std::collections::{HashMap, HashSet};
use std::fmt;
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, mpsc};
use std::thread;

use serde::de::{IgnoredAny, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};

use crate::models::{ScanResults, Tool};

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AppPersistentState {
    #[serde(default)]
    pub directories: Directories,
    #[serde(default, deserialize_with = "known_tools")]
    pub tools: HashMap<Tool, ToolState>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_browser_directory: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Directories {
    #[serde(default)]
    pub included: Vec<String>,
    #[serde(default)]
    pub excluded: Vec<String>,
    #[serde(default)]
    pub excluded_items: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolState {
    #[serde(default = "default_idle")]
    pub status: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scan_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub results: Option<ScanResults>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub checked_files: Vec<String>,
}

impl Default for ToolState {
    fn default() -> Self {
        ToolState {
            status: default_idle(),
            scan_id: None,
            error: None,
            results: None,
            checked_files: Vec::new(),
        }
    }
}

impl ToolState {
    pub fn remove_files(&mut self, tool: Tool, removed: &HashSet<&str>) {
        if let Some(results) = &mut self.results {
            results.remove_files(removed, tool.min_group_size());
        }
        let remaining: HashSet<&str> = self
            .results
            .iter()
            .flat_map(|r| &r.groups)
            .flat_map(|g| &g.files)
            .map(|f| f.path.as_str())
            .collect();
        self.checked_files
            .retain(|p| remaining.contains(p.as_str()));
    }
}

// Unknown tools are skipped unparsed so their state can't reject the whole state file
fn known_tools<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> Result<HashMap<Tool, ToolState>, D::Error> {
    struct KnownTools;

    impl<'de> Visitor<'de> for KnownTools {
        type Value = HashMap<Tool, ToolState>;

        fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
            f.write_str("a map of tool states")
        }

        fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
            let mut tools = HashMap::new();
            while let Some(id) = map.next_key::<String>()? {
                match serde_json::from_value(serde_json::Value::String(id)) {
                    Ok(tool) => {
                        tools.insert(tool, map.next_value()?);
                    }
                    Err(_) => {
                        map.next_value::<IgnoredAny>()?;
                    }
                }
            }
            Ok(tools)
        }
    }

    deserializer.deserialize_map(KnownTools)
}

fn default_idle() -> String {
    "idle".to_string()
}

pub fn load_state(path: &Path) -> AppPersistentState {
    if !path.exists() {
        return AppPersistentState::default();
    }
    fs::read_to_string(path)
        .map_err(|e| e.to_string())
        .and_then(|content| serde_json::from_str(&content).map_err(|e| e.to_string()))
        .unwrap_or_else(|e| {
            let backup = path.with_extension("json.bad");
            log::warn!(
                "Failed to load state file: {e}, moving it to {} and using defaults",
                backup.display()
            );
            if let Err(e) = fs::rename(path, &backup) {
                log::error!("Failed to back up state file: {e}");
            }
            AppPersistentState::default()
        })
}

pub fn save_state(state: &Mutex<AppPersistentState>, path: &Path) -> io::Result<()> {
    // Serializing under the write lock keeps an older snapshot from landing after a newer one
    static WRITE_LOCK: Mutex<()> = Mutex::new(());
    let _write = WRITE_LOCK.lock().unwrap();
    let content = serde_json::to_vec(&*state.lock().unwrap()).map_err(io::Error::other)?;

    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let temp_path = path.with_extension("tmp");
    let mut file = fs::File::create(&temp_path)?;
    file.write_all(&content)?;
    file.sync_all()?;
    drop(file);
    fs::rename(temp_path, path)
}

// Saves run on their own thread and save requests that arrive during a write are merged into one
pub fn spawn_saver(state: Arc<Mutex<AppPersistentState>>, path: PathBuf) -> mpsc::Sender<()> {
    let (sender, receiver) = mpsc::channel();
    thread::spawn(move || {
        while receiver.recv().is_ok() {
            while receiver.try_recv().is_ok() {}
            if let Err(e) = save_state(&state, &path) {
                log::error!("Failed to save state: {e}");
            }
        }
    });
    sender
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_unreadable_state_file() {
        let dir = std::env::temp_dir().join(format!("czkawka-state-test-{}", uuid::Uuid::new_v4()));
        fs::create_dir(&dir).unwrap();
        let path = dir.join("state.json");
        fs::write(&path, "{ not json").unwrap();

        let state = load_state(&path);

        assert!(state.tools.is_empty());
        assert_eq!(
            fs::read_to_string(dir.join("state.json.bad")).unwrap(),
            "{ not json"
        );
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn saves_compact_state() {
        let dir = std::env::temp_dir().join(format!("czkawka-state-test-{}", uuid::Uuid::new_v4()));
        let path = dir.join("state.json");
        let mut state = AppPersistentState::default();
        state.directories.included.push("/data".to_string());

        save_state(&Mutex::new(state), &path).unwrap();

        let saved: AppPersistentState = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
        assert_eq!(saved.directories.included, ["/data"]);
        assert!(!dir.join("state.tmp").exists());
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn skips_unknown_tools() {
        let state: AppPersistentState = serde_json::from_str(
            r#"{"tools": {"duplicates": {"status": "completed"}, "retired-tool": {}, "future-tool": {"results": [1, 2]}}}"#,
        )
        .unwrap();

        assert_eq!(state.tools.len(), 1);
        assert_eq!(state.tools[&Tool::Duplicates].status, "completed");
    }
}
