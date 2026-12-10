use std::sync::Arc;
use std::sync::atomic::AtomicBool;

use crossbeam_channel::Sender;
use czkawka_core::common::progress_data::ProgressData;
use czkawka_core::tools::empty_files::{EmptyFiles, EmptyFilesParameters};

use crate::models::{FileGroup, ScanRequest};
use crate::scanners::{configure_common_data, scanned_file, search, single_groups};

pub fn run(
    request: &ScanRequest,
    progress_sender: &Sender<ProgressData>,
    stop_flag: &Arc<AtomicBool>,
) -> Result<Vec<FileGroup>, String> {
    let mut finder = EmptyFiles::new(EmptyFilesParameters::default());
    configure_common_data(&mut finder, request);
    search(&mut finder, stop_flag, progress_sender)?;

    Ok(single_groups(finder.get_empty_files(), scanned_file))
}
