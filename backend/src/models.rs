use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::{Arc, Mutex, mpsc};

use serde::{Deserialize, Serialize};

use crate::state::{self, AppPersistentState};

pub struct AppState {
    pub scans: Mutex<HashMap<String, RunningScan>>,
    pub persistent: Arc<Mutex<AppPersistentState>>,
    state_path: PathBuf,
    saver: mpsc::Sender<()>,
}

impl AppState {
    pub fn new(persistent: AppPersistentState, state_path: PathBuf) -> Self {
        let persistent = Arc::new(Mutex::new(persistent));
        let saver = state::spawn_saver(Arc::clone(&persistent), state_path.clone());
        AppState {
            scans: Mutex::default(),
            persistent,
            state_path,
            saver,
        }
    }

    #[cfg(test)]
    pub fn in_memory() -> Self {
        let (saver, _) = mpsc::channel();
        AppState {
            scans: Mutex::default(),
            persistent: Arc::default(),
            state_path: PathBuf::new(),
            saver,
        }
    }

    pub fn save(&self) {
        let _ = self.saver.send(());
    }

    pub fn save_now(&self) -> std::io::Result<()> {
        state::save_state(&self.persistent, &self.state_path)
    }
}

pub type SharedProgress = Arc<Mutex<Option<ScanProgress>>>;

// Finished scans are answered from the tool state, so only running ones live here
pub struct RunningScan {
    pub progress: SharedProgress,
    pub stop_flag: Arc<std::sync::atomic::AtomicBool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScanProgress {
    pub stage_label: String,
    pub current_stage_idx: u8,
    pub max_stage_idx: u8,
    pub entries_checked: usize,
    pub entries_to_check: usize,
    pub bytes_checked: u64,
    pub bytes_to_check: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScanRequest {
    pub directories: Vec<String>,
    #[serde(default)]
    pub exclude_directories: Vec<String>,
    #[serde(default)]
    pub excluded_items: String,
    #[serde(default = "default_true")]
    pub hide_hard_links: bool,
    #[serde(default = "default_min_file_size")]
    pub min_file_size: u64,
    #[serde(default)]
    pub tool_id: Tool,
    // Big files configuration
    #[serde(default)]
    pub number_of_files: Option<u32>,
    #[serde(default)]
    pub search_mode: Option<String>,
    // Similar videos configuration
    #[serde(default)]
    pub tolerance: Option<i32>,
    #[serde(default)]
    pub vid_hash_duration: Option<u32>,
    #[serde(default)]
    pub crop_detect: Option<bool>,
    // Similar images configuration
    #[serde(default)]
    pub hash_alg: Option<String>,
    #[serde(default)]
    pub hash_size: Option<u8>,
    #[serde(default)]
    pub resize_filter: Option<String>,
    #[serde(default)]
    pub similarity: Option<u32>,
    // Same music configuration
    #[serde(default)]
    pub music_check_type: Option<String>,
    // Broken files configuration
    #[serde(default)]
    pub broken_file_types: Option<String>,
    // Bad extensions configuration
    #[serde(default)]
    pub include_files_without_extension: Option<bool>,
    // Bad names configuration
    #[serde(default)]
    pub bad_name_uppercase_extension: Option<bool>,
    #[serde(default)]
    pub bad_name_emoji: Option<bool>,
    #[serde(default)]
    pub bad_name_spaces: Option<bool>,
    #[serde(default)]
    pub bad_name_non_ascii: Option<bool>,
    #[serde(default)]
    pub bad_name_restricted_charset: Option<bool>,
    #[serde(default)]
    pub bad_name_allowed_chars: Option<String>,
    #[serde(default)]
    pub bad_name_dedupe_non_alnum: Option<bool>,
}

#[derive(Debug, Deserialize)]
pub struct FixRequest {
    pub tool_id: Tool,
    pub files: Vec<String>,
    // Bad names fix params
    #[serde(default)]
    pub bad_name_uppercase_extension: Option<bool>,
    #[serde(default)]
    pub bad_name_emoji: Option<bool>,
    #[serde(default)]
    pub bad_name_spaces: Option<bool>,
    #[serde(default)]
    pub bad_name_non_ascii: Option<bool>,
    #[serde(default)]
    pub bad_name_restricted_charset: Option<bool>,
    #[serde(default)]
    pub bad_name_allowed_chars: Option<String>,
    #[serde(default)]
    pub bad_name_dedupe_non_alnum: Option<bool>,
}

#[derive(Debug, Serialize)]
pub struct FailedFix {
    pub path: String,
    pub error: String,
}

#[derive(Debug, Serialize)]
pub struct FixResponse {
    pub fixed: Vec<String>,
    pub failed: Vec<FailedFix>,
}

fn default_true() -> bool {
    true
}

fn default_min_file_size() -> u64 {
    8192
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScanResponse {
    pub id: String,
    pub status: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScanStatusResponse {
    pub id: String,
    pub status: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub progress: Option<ScanProgress>,
    pub results: Option<ScanResults>,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScanResults {
    pub total_groups: usize,
    pub total_items: usize,
    pub wasted_bytes: u64,
    pub scanning_time_ms: u64,
    pub groups: Vec<FileGroup>,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Tool {
    #[default]
    Duplicates,
    EmptyFolders,
    BigFiles,
    EmptyFiles,
    Temporary,
    SimilarImages,
    SimilarVideos,
    SameMusic,
    InvalidSymlinks,
    BrokenFiles,
    BadExtensions,
    BadNames,
    ExifRemover,
}

impl Tool {
    pub fn min_group_size(self) -> usize {
        use Tool::*;
        match self {
            Duplicates | SimilarImages | SimilarVideos | SameMusic => 2,
            EmptyFolders | BigFiles | EmptyFiles | Temporary | InvalidSymlinks | BrokenFiles
            | BadExtensions | BadNames | ExifRemover => 1,
        }
    }
}

impl ScanResults {
    pub fn new(groups: Vec<FileGroup>, scanning_time_ms: u64) -> Self {
        let mut results = ScanResults {
            total_groups: 0,
            total_items: 0,
            wasted_bytes: 0,
            scanning_time_ms,
            groups,
        };
        results.update_totals();
        results
    }

    pub fn remove_files(&mut self, removed: &HashSet<&str>, min_group_size: usize) {
        for group in &mut self.groups {
            group.files.retain(|f| !removed.contains(f.path.as_str()));
        }
        self.groups.retain(|g| g.files.len() >= min_group_size);
        self.update_totals();
    }

    fn update_totals(&mut self) {
        self.total_groups = self.groups.len();
        self.total_items = self.groups.iter().map(|g| g.files.len()).sum();
        self.wasted_bytes = self
            .groups
            .iter()
            .map(|g| g.size * (g.files.len() as u64 - 1))
            .sum();
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScannedFile {
    pub path: String,
    pub modified_date: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dimensions: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub similarity: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub size: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub exif_tags: Option<Vec<ExifTag>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExifTag {
    pub name: String,
    pub code: u16,
    pub group: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileGroup {
    pub size: u64,
    pub files: Vec<ScannedFile>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DefaultsResponse {
    pub excluded_directories: Vec<String>,
    pub excluded_items: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default_directory: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DirectoryEntry {
    pub name: String,
    pub path: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DirectoryListingResponse {
    pub path: String,
    pub directories: Vec<DirectoryEntry>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BrowserDirectoryResponse {
    pub path: String,
}

#[derive(Debug, Deserialize)]
pub struct DeleteRequest {
    pub tool_id: Tool,
    pub files: Vec<String>,
}

#[derive(Debug, Serialize)]
pub struct FailedDeletion {
    pub path: String,
    pub error: String,
}

#[derive(Debug, Serialize)]
pub struct DeleteResponse {
    pub deleted: Vec<String>,
    /// Files that were already gone from disk (treated as success: cleared from results).
    pub missing: Vec<String>,
    pub failed: Vec<FailedDeletion>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum LinkType {
    Hard,
    Soft,
}

#[derive(Debug, Deserialize)]
pub struct LinkRequest {
    pub tool_id: Tool,
    pub link_type: LinkType,
    pub files: Vec<String>,
}

#[derive(Debug, Serialize)]
pub struct FailedLink {
    pub path: String,
    pub error: String,
}

#[derive(Debug, Serialize)]
pub struct LinkResponse {
    pub linked: Vec<String>,
    pub failed: Vec<FailedLink>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateDirectoriesRequest {
    #[serde(default)]
    pub included: Vec<String>,
    #[serde(default)]
    pub excluded: Vec<String>,
    #[serde(default)]
    pub excluded_items: String,
}

#[derive(Debug, Deserialize)]
pub struct UpdateToolStateRequest {
    #[serde(default)]
    pub checked_files: Vec<String>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateLastBrowserDirectoryRequest {
    pub path: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct DirectoryQuery {
    pub path: String,
    #[serde(default)]
    pub hidden: bool,
}

#[derive(Debug, Deserialize)]
pub struct FileQuery {
    pub path: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn group(paths: &[&str]) -> FileGroup {
        FileGroup {
            size: 10,
            files: paths
                .iter()
                .map(|p| ScannedFile {
                    path: p.to_string(),
                    modified_date: None,
                    dimensions: None,
                    similarity: None,
                    size: Some(10),
                    exif_tags: None,
                })
                .collect(),
        }
    }

    #[test]
    fn single_file_tools_keep_remaining_groups() {
        let mut r = ScanResults::new(vec![group(&["/a"]), group(&["/b"]), group(&["/c"])], 0);
        r.remove_files(&HashSet::from(["/a"]), Tool::BrokenFiles.min_group_size());
        assert_eq!(r.total_groups, 2);
        assert_eq!(r.total_items, 2);
    }

    #[test]
    fn group_tools_drop_groups_without_duplicates() {
        let mut r = ScanResults::new(vec![group(&["/a", "/b"]), group(&["/c", "/d", "/e"])], 0);
        r.remove_files(
            &HashSet::from(["/a", "/c"]),
            Tool::Duplicates.min_group_size(),
        );
        assert_eq!(r.total_groups, 1);
        assert_eq!(r.total_items, 2);
        assert_eq!(r.wasted_bytes, 10);
    }
}
