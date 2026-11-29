use std::sync::Arc;
use std::sync::atomic::AtomicBool;

use crossbeam_channel::Sender;
use czkawka_core::common::progress_data::ProgressData;
use czkawka_core::tools::exif_remover::ExifRemover;

use crate::models::{ExifTag, FileGroup, ScanRequest, ScannedFile};
use crate::scanners::{configure_common_data, scanned_file, search, single_groups};

pub fn run(
    request: &ScanRequest,
    progress_sender: &Sender<ProgressData>,
    stop_flag: &Arc<AtomicBool>,
) -> Result<Vec<FileGroup>, String> {
    let mut finder = ExifRemover::new(Default::default());
    configure_common_data(&mut finder, request);
    search(&mut finder, stop_flag, progress_sender)?;

    Ok(single_groups(finder.get_exif_files(), |entry| {
        let count = entry.exif_tags.len();
        ScannedFile {
            similarity: Some(format!("{count} tag{}", if count == 1 { "" } else { "s" })),
            exif_tags: Some(
                entry
                    .exif_tags
                    .iter()
                    .map(|tag| ExifTag {
                        name: tag.name.clone(),
                        code: tag.code,
                        group: tag.group.clone(),
                    })
                    .collect(),
            ),
            ..scanned_file(entry)
        }
    }))
}
