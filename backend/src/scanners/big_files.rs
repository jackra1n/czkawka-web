use std::sync::Arc;
use std::sync::atomic::AtomicBool;

use crossbeam_channel::Sender;
use czkawka_core::common::progress_data::ProgressData;
use czkawka_core::tools::big_file::{BigFile, BigFileParameters, SearchMode};

use crate::models::{FileGroup, ScanRequest};
use crate::scanners::{configure_common_data, scanned_file, search, single_groups};

pub fn run(
    request: &ScanRequest,
    progress_sender: &Sender<ProgressData>,
    stop_flag: &Arc<AtomicBool>,
) -> Result<Vec<FileGroup>, String> {
    let number_of_files = request.number_of_files.unwrap_or(50).max(1) as usize;
    let search_mode = match request.search_mode.as_deref() {
        Some("smallest") => SearchMode::SmallestFiles,
        _ => SearchMode::BiggestFiles,
    };

    let mut finder = BigFile::new(BigFileParameters::new(number_of_files, search_mode));
    configure_common_data(&mut finder, request);
    search(&mut finder, stop_flag, progress_sender)?;

    Ok(single_groups(finder.get_big_files(), scanned_file))
}
