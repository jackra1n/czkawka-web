use std::sync::Arc;
use std::sync::atomic::AtomicBool;

use crossbeam_channel::Sender;
use czkawka_core::common::model::{CheckingMethod, HashType};
use czkawka_core::common::progress_data::ProgressData;
use czkawka_core::tools::duplicate::{DuplicateFinder, DuplicateFinderParameters};

use crate::models::{FileGroup, ScanRequest};
use crate::scanners::{configure_common_data, file_group, scanned_file, search};

pub fn run(
    request: &ScanRequest,
    progress_sender: &Sender<ProgressData>,
    stop_flag: &Arc<AtomicBool>,
) -> Result<Vec<FileGroup>, String> {
    let params = DuplicateFinderParameters::new(
        CheckingMethod::Hash,
        HashType::Blake3,
        true,
        8192,
        257144,
        false,
    );
    let mut finder = DuplicateFinder::new(params);
    configure_common_data(&mut finder, request);
    search(&mut finder, stop_flag, progress_sender)?;

    Ok(finder
        .get_files_sorted_by_hash()
        .values()
        .flatten()
        .filter(|g| g.len() > 1)
        .map(|g| file_group(g.iter().map(scanned_file).collect()))
        .collect())
}
