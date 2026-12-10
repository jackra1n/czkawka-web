use std::sync::Arc;
use std::sync::atomic::AtomicBool;

use crossbeam_channel::Sender;
use czkawka_core::common::progress_data::ProgressData;
use czkawka_core::tools::broken_files::{BrokenFiles, BrokenFilesParameters, CheckedTypes};

use crate::models::{FileGroup, ScanRequest, ScannedFile};
use crate::scanners::{configure_common_data, scanned_file, search, single_groups};

pub fn run(
    request: &ScanRequest,
    progress_sender: &Sender<ProgressData>,
    stop_flag: &Arc<AtomicBool>,
) -> Result<Vec<FileGroup>, String> {
    let mut checked_types = CheckedTypes::NONE;

    if let Some(ref types) = request.broken_file_types {
        for t in types.split(',') {
            match t.trim().to_lowercase().as_str() {
                "pdf" => checked_types |= CheckedTypes::PDF,
                "audio" => checked_types |= CheckedTypes::AUDIO,
                "image" => checked_types |= CheckedTypes::IMAGE,
                "archive" => checked_types |= CheckedTypes::ARCHIVE,
                "video" | "video_ffprobe" => checked_types |= CheckedTypes::VIDEO_FFPROBE,
                "video_ffmpeg" => checked_types |= CheckedTypes::VIDEO_FFMPEG,
                _ => {}
            }
        }
    }

    if checked_types == CheckedTypes::NONE {
        checked_types = CheckedTypes::PDF
            | CheckedTypes::AUDIO
            | CheckedTypes::IMAGE
            | CheckedTypes::ARCHIVE
            | CheckedTypes::VIDEO_FFPROBE;
    }

    let params = BrokenFilesParameters::new(checked_types);
    let mut finder = BrokenFiles::new(params);
    configure_common_data(&mut finder, request);
    search(&mut finder, stop_flag, progress_sender)?;

    Ok(single_groups(finder.get_broken_files(), |entry| {
        ScannedFile {
            similarity: Some(entry.get_error_string()),
            ..scanned_file(entry)
        }
    }))
}
