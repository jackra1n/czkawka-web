use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::Arc;

use axum::{
    Json,
    extract::{Query, Request, State},
    http::{HeaderValue, StatusCode, header},
    response::IntoResponse,
};
use tower::ServiceExt;
use tower_http::services::ServeFile;

use crate::models::{
    AppState, DeleteRequest, DeleteResponse, FailedDeletion, FailedLink, FileQuery, LinkRequest,
    LinkResponse, LinkType, ScannedFile,
};
use crate::state;
use czkawka_core::common::{make_file_symlink, make_hard_link};

pub const NOT_IN_RESULTS: &str = "File not found in scan results";

pub async fn delete_files(
    State(state): State<Arc<AppState>>,
    Json(request): Json<DeleteRequest>,
) -> (StatusCode, Json<DeleteResponse>) {
    let mut deleted = Vec::new();
    let mut missing = Vec::new();
    let mut failed = Vec::new();

    let (files, unknown) = partition_result_files(&state, &request.tool_id, &request.files);
    failed.extend(unknown.into_iter().map(|path| FailedDeletion {
        path,
        error: NOT_IN_RESULTS.to_string(),
    }));
    let files: Vec<String> = files.into_iter().map(|f| f.path).collect();

    let outcomes = match tokio::task::spawn_blocking(move || {
        files
            .into_iter()
            .map(|path| {
                let outcome = delete_path(&path);
                (path, outcome)
            })
            .collect::<Vec<_>>()
    })
    .await
    {
        Ok(outcomes) => outcomes,
        Err(e) => {
            log::error!("Delete task failed: {e}");
            failed.push(FailedDeletion {
                path: String::new(),
                error: format!("Internal task error: {e}"),
            });
            Vec::new()
        }
    };

    for (path, outcome) in outcomes {
        match outcome {
            DeleteOutcome::Deleted => deleted.push(path),
            // The file is already gone, which is the outcome we wanted anyway.
            // Treat it as success so the stale entry gets cleared from results.
            DeleteOutcome::Missing => {
                log::info!("Already gone, clearing from results: {path}");
                missing.push(path);
            }
            DeleteOutcome::Failed(error) => {
                log::warn!("Failed to delete {path}: {error}");
                failed.push(FailedDeletion { path, error });
            }
        }
    }

    // Both genuinely deleted and already-missing files should be pruned from state.
    let removed: HashSet<&str> = deleted
        .iter()
        .chain(missing.iter())
        .map(String::as_str)
        .collect();

    if !removed.is_empty() {
        let mut persistent = state.persistent.lock().unwrap();
        if let Some(tool) = persistent.tools.get_mut(&request.tool_id) {
            tool.remove_files(&request.tool_id, &removed);

            if let Err(e) = state::save_state(&state.state_path, &persistent) {
                log::error!("Failed to save state after deletion: {e}");
            }
        }
    }

    (
        StatusCode::OK,
        Json(DeleteResponse {
            deleted,
            missing,
            failed,
        }),
    )
}

pub fn partition_result_files(
    state: &AppState,
    tool_id: &str,
    paths: &[String],
) -> (Vec<ScannedFile>, Vec<String>) {
    let persistent = state.persistent.lock().unwrap();
    let known: HashMap<&str, &ScannedFile> = persistent
        .tools
        .get(tool_id)
        .and_then(|t| t.results.as_ref())
        .into_iter()
        .flat_map(|r| &r.groups)
        .flat_map(|g| &g.files)
        .map(|f| (f.path.as_str(), f))
        .collect();
    let mut found = Vec::new();
    let mut unknown = Vec::new();
    for path in paths {
        match known.get(path.as_str()) {
            Some(file) => found.push((*file).clone()),
            None => unknown.push(path.clone()),
        }
    }
    (found, unknown)
}

fn link_file(link_type: LinkType, original: &str, target: &str) -> std::io::Result<()> {
    if !std::fs::symlink_metadata(original).is_ok_and(|m| m.is_file()) {
        return Err(std::io::Error::other(format!(
            "Link source {original} is missing or not a regular file"
        )));
    }
    match link_type {
        LinkType::Hard => make_hard_link(original, target),
        LinkType::Soft => make_file_symlink(original, target),
    }
}

enum DeleteOutcome {
    Deleted,
    Missing,
    Failed(String),
}

fn delete_path(path: &str) -> DeleteOutcome {
    let metadata = match std::fs::symlink_metadata(path) {
        Ok(metadata) => metadata,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return DeleteOutcome::Missing,
        Err(e) => return DeleteOutcome::Failed(e.to_string()),
    };
    let result = if metadata.is_dir() {
        remove_empty_tree(std::path::Path::new(path))
    } else {
        std::fs::remove_file(path)
    };
    match result {
        Ok(()) => DeleteOutcome::Deleted,
        Err(e) => DeleteOutcome::Failed(e.to_string()),
    }
}

fn remove_empty_tree(path: &std::path::Path) -> std::io::Result<()> {
    for entry in std::fs::read_dir(path)? {
        let entry = entry?;
        if entry.file_type()?.is_dir() {
            remove_empty_tree(&entry.path())?;
        }
    }
    std::fs::remove_dir(path)
}

pub async fn serve_file(
    Query(query): Query<FileQuery>,
    req: Request,
) -> Result<impl IntoResponse, (StatusCode, String)> {
    let path = PathBuf::from(&query.path);

    if !path.is_file() {
        return Err((StatusCode::NOT_FOUND, "File not found".to_string()));
    }

    let service = ServeFile::new(path);
    match service.oneshot(req).await {
        Ok(res) => {
            let mut res = res.into_response();
            let headers = res.headers_mut();
            headers.insert(
                header::X_CONTENT_TYPE_OPTIONS,
                HeaderValue::from_static("nosniff"),
            );
            headers.insert(
                header::CONTENT_SECURITY_POLICY,
                HeaderValue::from_static("sandbox"),
            );
            Ok(res)
        }
        Err(err) => {
            log::error!("Failed to serve file: {:?}", err);
            Err((
                StatusCode::INTERNAL_SERVER_ERROR,
                "Failed to serve file".to_string(),
            ))
        }
    }
}

pub async fn link_files(
    State(state): State<Arc<AppState>>,
    Json(request): Json<LinkRequest>,
) -> (StatusCode, Json<LinkResponse>) {
    let mut linked = Vec::new();
    let mut failed = Vec::new();

    let checked_set: HashSet<&str> = request.files.iter().map(String::as_str).collect();
    let mut grouped_checked_files: HashSet<&str> = HashSet::new();
    let mut link_plans = Vec::new();

    // 1. lock the state briefly, plan links, and immediately capture immediate failures
    {
        let persistent = state.persistent.lock().unwrap();
        let tool = match persistent.tools.get(&request.tool_id) {
            Some(t) => t,
            None => {
                return (
                    StatusCode::BAD_REQUEST,
                    Json(LinkResponse {
                        linked,
                        failed: vec![FailedLink {
                            path: String::new(),
                            error: "Tool state not found".to_string(),
                        }],
                    }),
                );
            }
        };
        let results = match &tool.results {
            Some(r) => r,
            None => {
                return (
                    StatusCode::BAD_REQUEST,
                    Json(LinkResponse {
                        linked,
                        failed: vec![FailedLink {
                            path: String::new(),
                            error: "No scan results found".to_string(),
                        }],
                    }),
                );
            }
        };

        for group in &results.groups {
            let (checked, unchecked): (Vec<_>, Vec<_>) = group
                .files
                .iter()
                .map(|f| f.path.as_str())
                .partition(|p| checked_set.contains(p));
            grouped_checked_files
                .extend(checked.iter().filter_map(|p| checked_set.get(*p).copied()));

            match unchecked.first() {
                Some(original) => {
                    for path in checked {
                        link_plans.push((original.to_string(), path.to_string()));
                    }
                }
                None => {
                    for path in checked {
                        failed.push(FailedLink {
                            path: path.to_string(),
                            error: "All files in this group are checked, leave one unchecked to link to"
                                .to_string(),
                        });
                    }
                }
            }
        }
    };

    // 2. identify requested files that weren't even in the scan results
    for file in &request.files {
        if !grouped_checked_files.contains(file.as_str()) {
            failed.push(FailedLink {
                path: file.clone(),
                error: NOT_IN_RESULTS.to_string(),
            });
        }
    }

    // 3. perform the blocking linking operations
    if !link_plans.is_empty() {
        let link_type = request.link_type;
        let link_results = match tokio::task::spawn_blocking(move || {
            let mut linked_paths = Vec::new();
            let mut failed_links = Vec::new();

            for (orig, derived) in link_plans {
                match link_file(link_type, &orig, &derived) {
                    Ok(()) => linked_paths.push(derived),
                    Err(e) => {
                        log::warn!("Failed to link {} to original {}: {}", derived, orig, e);
                        failed_links.push(FailedLink {
                            path: derived,
                            error: e.to_string(),
                        });
                    }
                }
            }
            (linked_paths, failed_links)
        })
        .await
        {
            Ok(res) => res,
            Err(e) => {
                log::error!("Spawn blocking task failed: {:?}", e);
                return (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    Json(LinkResponse {
                        linked: vec![],
                        failed: vec![FailedLink {
                            path: String::new(),
                            error: format!("Internal task error: {e}"),
                        }],
                    }),
                );
            }
        };

        let (successful_linked, mut failed_links) = link_results;
        linked.extend(successful_linked);
        failed.append(&mut failed_links);
    }

    // 4. update the backend state
    if !linked.is_empty() {
        let linked_set: HashSet<&str> = linked.iter().map(String::as_str).collect();
        let mut persistent = state.persistent.lock().unwrap();
        if let Some(tool) = persistent.tools.get_mut(&request.tool_id) {
            tool.remove_files(&request.tool_id, &linked_set);
            if let Err(e) = state::save_state(&state.state_path, &persistent) {
                log::error!("Failed to save state after linking files: {e}");
            }
        }
    }

    (StatusCode::OK, Json(LinkResponse { linked, failed }))
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use crate::models::{FileGroup, ScanResults, ScannedFile};
    use crate::state::ToolState;
    use std::os::unix::fs::MetadataExt;

    fn file(path: &std::path::Path) -> ScannedFile {
        ScannedFile {
            path: path.to_string_lossy().to_string(),
            modified_date: None,
            dimensions: None,
            similarity: None,
            size: Some(4),
            exif_tags: None,
        }
    }

    #[test]
    fn deletes_nested_empty_folders_and_directory_symlinks() {
        let dir =
            std::env::temp_dir().join(format!("czkawka-delete-test-{}", uuid::Uuid::new_v4()));
        let empty = dir.join("empty");
        let full = dir.join("full");
        let link = dir.join("link");
        std::fs::create_dir_all(empty.join("nested")).unwrap();
        std::fs::create_dir_all(&full).unwrap();
        std::fs::write(full.join("file"), "data").unwrap();
        std::os::unix::fs::symlink(&full, &link).unwrap();

        assert!(matches!(
            delete_path(empty.to_str().unwrap()),
            DeleteOutcome::Deleted
        ));
        assert!(!empty.exists());
        assert!(matches!(
            delete_path(link.to_str().unwrap()),
            DeleteOutcome::Deleted
        ));
        assert!(full.join("file").exists());
        assert!(matches!(
            delete_path(full.to_str().unwrap()),
            DeleteOutcome::Failed(_)
        ));
        assert!(matches!(
            delete_path(empty.to_str().unwrap()),
            DeleteOutcome::Missing
        ));
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn refuses_to_link_to_missing_or_symlinked_source() {
        let dir =
            std::env::temp_dir().join(format!("czkawka-source-test-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir(&dir).unwrap();
        let original = dir.join("a");
        let symlink = dir.join("b");
        std::fs::write(&original, "data").unwrap();
        std::os::unix::fs::symlink(&original, &symlink).unwrap();
        let path = |p: &std::path::Path| p.to_string_lossy().to_string();

        assert!(link_file(LinkType::Soft, &path(&symlink), &path(&original)).is_err());
        assert!(
            link_file(
                LinkType::Soft,
                &path(&dir.join("missing")),
                &path(&original)
            )
            .is_err()
        );
        assert_eq!(std::fs::read_to_string(&original).unwrap(), "data");
        assert!(std::fs::symlink_metadata(&original).unwrap().is_file());
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[tokio::test]
    async fn links_checked_files_to_an_unchecked_file() {
        let dir = std::env::temp_dir().join(format!("czkawka-link-test-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir(&dir).unwrap();
        let paths: Vec<_> = ["a", "b", "c", "d"].iter().map(|n| dir.join(n)).collect();
        for path in &paths {
            std::fs::write(path, "same").unwrap();
        }
        let groups = vec![
            FileGroup {
                size: 4,
                hash: String::new(),
                files: vec![file(&paths[0]), file(&paths[1])],
            },
            FileGroup {
                size: 4,
                hash: String::new(),
                files: vec![file(&paths[2]), file(&paths[3])],
            },
        ];
        let state = Arc::new(AppState {
            scans: Default::default(),
            persistent: Default::default(),
            state_path: dir.join("state.json"),
        });
        state.persistent.lock().unwrap().tools.insert(
            "duplicates".to_string(),
            ToolState {
                results: Some(ScanResults {
                    total_groups: 2,
                    total_items: 4,
                    wasted_bytes: 8,
                    scanning_time_ms: 0,
                    groups,
                }),
                ..Default::default()
            },
        );
        let checked = [&paths[1], &paths[2], &paths[3]];
        let request = LinkRequest {
            tool_id: "duplicates".to_string(),
            link_type: LinkType::Hard,
            files: checked
                .iter()
                .map(|p| p.to_string_lossy().to_string())
                .collect(),
        };

        let (_, Json(response)) = link_files(State(Arc::clone(&state)), Json(request)).await;

        assert_eq!(
            response.linked,
            vec![paths[1].to_string_lossy().to_string()]
        );
        assert_eq!(response.failed.len(), 2);
        let inode = |p: &std::path::Path| std::fs::metadata(p).unwrap().ino();
        assert_eq!(inode(&paths[0]), inode(&paths[1]));
        assert_ne!(inode(&paths[2]), inode(&paths[3]));
        std::fs::remove_dir_all(dir).unwrap();
    }
}
