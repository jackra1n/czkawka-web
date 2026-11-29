use std::sync::Arc;
use std::sync::atomic::AtomicBool;

use crossbeam_channel::Sender;
use czkawka_core::common::progress_data::ProgressData;
use czkawka_core::tools::bad_extensions::{BadExtensions, BadExtensionsParameters};

use crate::models::{FileGroup, ScanRequest, ScannedFile};
use crate::scanners::{configure_common_data, scanned_file, search, single_groups};

const EXTENSION_SEPARATOR: &str = " -> ";

pub fn proper_extension(file: &ScannedFile) -> Option<&str> {
    let (_, proper) = file
        .similarity
        .as_deref()?
        .rsplit_once(EXTENSION_SEPARATOR)?;
    Some(proper)
}

pub fn run(
    request: &ScanRequest,
    progress_sender: &Sender<ProgressData>,
    stop_flag: &Arc<AtomicBool>,
) -> Result<Vec<FileGroup>, String> {
    let params = BadExtensionsParameters {
        include_files_without_extension: request.include_files_without_extension.unwrap_or(false),
    };

    let mut finder = BadExtensions::new(params);
    configure_common_data(&mut finder, request);
    search(&mut finder, stop_flag, progress_sender)?;

    Ok(single_groups(finder.get_bad_extensions_files(), |entry| {
        let current = if entry.current_extension.is_empty() {
            "(none)"
        } else {
            &entry.current_extension
        };
        ScannedFile {
            similarity: Some(format!(
                "{current}{EXTENSION_SEPARATOR}{}",
                entry.proper_extension
            )),
            ..scanned_file(entry)
        }
    }))
}
