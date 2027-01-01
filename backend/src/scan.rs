use std::time::Instant;

use crossbeam_channel::unbounded;
use czkawka_core::common::progress_data::ProgressData;

use crate::models::{ScanRequest, ScanResults, SharedProgress, Tool};
use crate::scanners::{self, spawn_progress_reader};

pub fn run_scan(
    request: ScanRequest,
    shared_progress: SharedProgress,
    stop_flag: std::sync::Arc<std::sync::atomic::AtomicBool>,
) -> Result<ScanResults, String> {
    let (sender, receiver) = unbounded::<ProgressData>();

    let reader_handle = spawn_progress_reader(receiver, shared_progress);

    let started = Instant::now();
    let result = match request.tool_id {
        Tool::BadExtensions => scanners::bad_extensions::run(&request, &sender, &stop_flag),
        Tool::BadNames => scanners::bad_names::run(&request, &sender, &stop_flag),
        Tool::BigFiles => scanners::big_files::run(&request, &sender, &stop_flag),
        Tool::BrokenFiles => scanners::broken_files::run(&request, &sender, &stop_flag),
        Tool::Duplicates => scanners::duplicates::run(&request, &sender, &stop_flag),
        Tool::EmptyFiles => scanners::empty_files::run(&request, &sender, &stop_flag),
        Tool::EmptyFolders => scanners::empty_folders::run(&request, &sender, &stop_flag),
        Tool::ExifRemover => scanners::exif_remover::run(&request, &sender, &stop_flag),
        Tool::InvalidSymlinks => scanners::invalid_symlinks::run(&request, &sender, &stop_flag),
        Tool::SameMusic => scanners::same_music::run(&request, &sender, &stop_flag),
        Tool::SimilarImages => scanners::similar_images::run(&request, &sender, &stop_flag),
        Tool::SimilarVideos => scanners::similar_videos::run(&request, &sender, &stop_flag),
        Tool::Temporary => scanners::temporary::run(&request, &sender, &stop_flag),
    };

    drop(sender);
    let _ = reader_handle.join();

    result.map(|groups| ScanResults::new(groups, started.elapsed().as_millis() as u64))
}
