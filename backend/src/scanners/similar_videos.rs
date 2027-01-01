use std::sync::Arc;
use std::sync::atomic::AtomicBool;

use crossbeam_channel::Sender;
use czkawka_core::common::progress_data::ProgressData;
use czkawka_core::tools::similar_videos::{SimilarVideos, SimilarVideosParameters};

use crate::models::{FileGroup, ScanRequest, ScannedFile};
use crate::scanners::{configure_common_data, scanned_file, search, similar_groups};

pub fn run(
    request: &ScanRequest,
    progress_sender: &Sender<ProgressData>,
    stop_flag: &Arc<AtomicBool>,
) -> Result<Vec<FileGroup>, String> {
    let tolerance = request.tolerance.unwrap_or(5).clamp(0, 20);
    let duration = request.vid_hash_duration.unwrap_or(10).clamp(2, 60);
    let crop_detect = request
        .crop_detect
        .unwrap_or(czkawka_core::tools::similar_videos::DEFAULT_CROP_DETECT);

    let params = SimilarVideosParameters::new(
        tolerance,
        false,
        false,
        czkawka_core::tools::similar_videos::DEFAULT_SKIP_FORWARD_AMOUNT,
        duration,
        crop_detect,
        czkawka_core::tools::similar_videos::DEFAULT_WINDOW_COUNT,
        czkawka_core::tools::similar_videos::DEFAULT_DURATION_TOLERANCE_PCT,
        czkawka_core::tools::similar_videos::DEFAULT_MIN_MATCHING_WINDOWS,
        czkawka_core::tools::similar_videos::DEFAULT_SUBCLIP_MIN_MATCH,
        false,
        czkawka_core::tools::similar_videos::DEFAULT_VIDEO_PERCENTAGE_FOR_THUMBNAIL,
        false,
        czkawka_core::tools::similar_videos::DEFAULT_THUMBNAIL_GRID_TILES_PER_SIDE,
        false,
        czkawka_core::tools::similar_videos::DEFAULT_AUDIO_SIMILARITY_PERCENT,
        czkawka_core::tools::similar_videos::DEFAULT_AUDIO_MAXIMUM_DIFFERENCE,
        czkawka_core::tools::similar_videos::DEFAULT_AUDIO_LENGTH_RATIO,
        czkawka_core::tools::similar_videos::DEFAULT_AUDIO_MIN_DURATION_SECONDS,
    );

    let mut finder = SimilarVideos::new(params);
    configure_common_data(&mut finder, request);
    search(&mut finder, stop_flag, progress_sender)?;

    Ok(similar_groups(finder.get_similar_videos(), |entry| {
        ScannedFile {
            dimensions: entry
                .width
                .zip(entry.height)
                .map(|(w, h)| format!("{w}x{h}")),
            similarity: entry
                .duration
                .map(|d| format!("{:02}:{:02}", (d / 60.0) as u32, (d % 60.0) as u32)),
            ..scanned_file(entry)
        }
    }))
}
