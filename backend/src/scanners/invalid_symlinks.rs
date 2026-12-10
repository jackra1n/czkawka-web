use std::sync::Arc;
use std::sync::atomic::AtomicBool;

use crossbeam_channel::Sender;
use czkawka_core::common::progress_data::ProgressData;
use czkawka_core::tools::invalid_symlinks::InvalidSymlinks;

use crate::models::{FileGroup, ScanRequest, ScannedFile};
use crate::scanners::{configure_common_data, scanned_file, search, single_groups};

pub fn run(
    request: &ScanRequest,
    progress_sender: &Sender<ProgressData>,
    stop_flag: &Arc<AtomicBool>,
) -> Result<Vec<FileGroup>, String> {
    let mut finder = InvalidSymlinks::new();
    configure_common_data(&mut finder, request);
    search(&mut finder, stop_flag, progress_sender)?;

    Ok(single_groups(finder.get_invalid_symlinks(), |entry| {
        ScannedFile {
            similarity: Some(format!(
                "{} ({})",
                entry.symlink_info.destination_path.to_string_lossy(),
                entry.symlink_info.type_of_error
            )),
            ..scanned_file(entry)
        }
    }))
}
