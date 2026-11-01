use std::collections::HashSet;
use std::path::Path;
use std::sync::Arc;
use std::time::UNIX_EPOCH;

use axum::{Json, extract::State, http::StatusCode};

use czkawka_core::tools::bad_names::NameIssues;
use czkawka_core::tools::bad_names::core::check_and_generate_new_name;
use czkawka_core::tools::exif_remover::core::{clean_exif_tags, extract_exif_tags_public};

use crate::handlers::files::{NOT_IN_RESULTS, partition_result_files};
use crate::models::{AppState, FailedFix, FixRequest, FixResponse, ScannedFile};
use crate::scanners::bad_extensions::proper_extension;
use crate::state;

pub async fn fix_files(
    State(state): State<Arc<AppState>>,
    Json(request): Json<FixRequest>,
) -> (StatusCode, Json<FixResponse>) {
    if !matches!(
        request.tool_id.as_str(),
        "exif-remover" | "bad-names" | "bad-extensions"
    ) {
        return (
            StatusCode::BAD_REQUEST,
            Json(FixResponse {
                fixed: vec![],
                failed: vec![FailedFix {
                    path: String::new(),
                    error: format!("Unsupported fix tool_id: {}", request.tool_id),
                }],
            }),
        );
    }

    let (files, unknown) = partition_result_files(&state, &request.tool_id, &request.files);
    let mut failed: Vec<FailedFix> = unknown
        .into_iter()
        .map(|path| FailedFix {
            path,
            error: NOT_IN_RESULTS.to_string(),
        })
        .collect();

    let tool_id = request.tool_id.clone();
    let fixed = match tokio::task::spawn_blocking(move || fix_all(&request, files)).await {
        Ok((fixed, mut fix_failed)) => {
            failed.append(&mut fix_failed);
            fixed
        }
        Err(e) => {
            log::error!("Fix task failed: {e}");
            failed.push(FailedFix {
                path: String::new(),
                error: format!("Internal task error: {e}"),
            });
            Vec::new()
        }
    };

    if !fixed.is_empty() {
        let fixed_set: HashSet<&str> = fixed.iter().map(String::as_str).collect();
        let mut persistent = state.persistent.lock().unwrap();
        if let Some(tool) = persistent.tools.get_mut(&tool_id) {
            tool.remove_files(&tool_id, &fixed_set);
            if let Err(e) = state::save_state(&state.state_path, &persistent) {
                log::error!("Failed to save state after fixing files: {e}");
            }
        }
    }

    (StatusCode::OK, Json(FixResponse { fixed, failed }))
}

fn fix_all(request: &FixRequest, files: Vec<ScannedFile>) -> (Vec<String>, Vec<FailedFix>) {
    let name_issues = name_issues(request);
    let mut fixed = Vec::new();
    let mut failed = Vec::new();
    for file in files {
        let result = match request.tool_id.as_str() {
            "exif-remover" => fix_exif(&file.path),
            "bad-names" => fix_bad_name(&file.path, &name_issues),
            _ => fix_bad_extension(&file),
        };
        match result {
            Ok(()) => fixed.push(file.path),
            Err(error) => failed.push(FailedFix {
                path: file.path,
                error,
            }),
        }
    }
    (fixed, failed)
}

fn name_issues(request: &FixRequest) -> NameIssues {
    NameIssues {
        uppercase_extension: request.bad_name_uppercase_extension.unwrap_or(true),
        emoji_used: request.bad_name_emoji.unwrap_or(true),
        space_at_start_or_end: request.bad_name_spaces.unwrap_or(true),
        non_ascii_graphical: request.bad_name_non_ascii.unwrap_or(true),
        restricted_charset_allowed: if request.bad_name_restricted_charset.unwrap_or(false) {
            let chars: Vec<char> = request
                .bad_name_allowed_chars
                .as_deref()
                .unwrap_or("_- .")
                .chars()
                .collect();
            Some(chars)
        } else {
            None
        },
        remove_duplicated_non_alphanumeric: request.bad_name_dedupe_non_alnum.unwrap_or(false),
    }
}

fn fix_exif(path: &str) -> Result<(), String> {
    let tags = extract_exif_tags_public(Path::new(path))
        .map_err(|e| format!("Failed to extract EXIF: {e}"))?;
    if tags.is_empty() {
        return Ok(());
    }
    let tags_to_remove: Vec<(u16, String)> = tags.into_iter().collect();
    clean_exif_tags(path, &tags_to_remove, true)
        .map_err(|e| format!("Failed to clean EXIF: {e}"))?;
    Ok(())
}

fn fix_bad_name(path: &str, checked_issues: &NameIssues) -> Result<(), String> {
    let new_name = check_and_generate_new_name(Path::new(path), checked_issues)
        .ok_or_else(|| "No name change needed".to_string())?;
    let new_path = Path::new(path).with_file_name(&new_name);
    if new_path.exists() {
        return Err(format!(
            "Target file already exists: {}",
            new_path.display()
        ));
    }
    std::fs::rename(path, &new_path).map_err(|e| format!("Rename failed: {e}"))?;
    Ok(())
}

fn fix_bad_extension(file: &ScannedFile) -> Result<(), String> {
    let proper_ext = proper_extension(file)
        .ok_or_else(|| "Missing scanned extension, rescan to fix this file".to_string())?;
    let path = Path::new(&file.path);
    let metadata = std::fs::metadata(path).map_err(|e| format!("Failed to read file: {e}"))?;
    let modified = metadata
        .modified()
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map(|d| d.as_secs() * 1000);
    if file.size != Some(metadata.len())
        || (file.modified_date.is_some() && modified != file.modified_date)
    {
        return Err("File changed since the scan, rescan to fix it".to_string());
    }
    let current_ext = path.extension().and_then(|e| e.to_str()).unwrap_or("");
    if current_ext.eq_ignore_ascii_case(proper_ext) {
        return Ok(());
    }
    let new_path = path.with_extension(proper_ext);
    if new_path.exists() {
        return Err(format!(
            "Target file already exists: {}",
            new_path.display()
        ));
    }
    std::fs::rename(path, &new_path).map_err(|e| format!("Rename failed: {e}"))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renames_bad_extension_only_when_unchanged_since_scan() {
        let dir = std::env::temp_dir().join(format!("czkawka-fix-test-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir(&dir).unwrap();
        let path = dir.join("photo.jpg");
        std::fs::write(&path, "data").unwrap();
        let modified = std::fs::metadata(&path)
            .unwrap()
            .modified()
            .unwrap()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs()
            * 1000;
        let file = |size| ScannedFile {
            path: path.to_string_lossy().to_string(),
            modified_date: Some(modified),
            dimensions: None,
            similarity: Some("jpg -> png".to_string()),
            size: Some(size),
            exif_tags: None,
        };

        assert!(fix_bad_extension(&file(5)).is_err());
        assert!(path.exists());
        assert!(fix_bad_extension(&file(4)).is_ok());
        assert!(dir.join("photo.png").exists());
        std::fs::remove_dir_all(dir).unwrap();
    }
}
