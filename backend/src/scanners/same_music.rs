use std::sync::Arc;
use std::sync::atomic::AtomicBool;

use crossbeam_channel::Sender;
use czkawka_core::common::model::CheckingMethod;
use czkawka_core::common::progress_data::ProgressData;
use czkawka_core::tools::same_music::{MusicSimilarity, SameMusic, SameMusicParameters};

use crate::models::{FileGroup, ScanRequest, ScannedFile};
use crate::scanners::{configure_common_data, scanned_file, search, similar_groups};

pub fn run(
    request: &ScanRequest,
    progress_sender: &Sender<ProgressData>,
    stop_flag: &Arc<AtomicBool>,
) -> Result<Vec<FileGroup>, String> {
    let check_type = request
        .music_check_type
        .as_deref()
        .map(|s| match s.to_lowercase().as_str() {
            "content" | "audio_content" | "fingerprint" => Ok(CheckingMethod::AudioContent),
            "tags" | "audio_tags" | "metadata" => Ok(CheckingMethod::AudioTags),
            _ => Err(format!("Unknown music check type: {s}")),
        })
        .transpose()?
        .unwrap_or(CheckingMethod::AudioTags);

    // The constructor requires nonempty tag criteria even in fingerprint mode.
    let music_similarity = MusicSimilarity::TRACK_TITLE
        | MusicSimilarity::TRACK_ARTIST
        | MusicSimilarity::YEAR
        | MusicSimilarity::LENGTH
        | MusicSimilarity::GENRE
        | MusicSimilarity::BITRATE;

    let params = SameMusicParameters::new(music_similarity, true, check_type, 5.0, 5.0, true);

    let mut finder = SameMusic::new(params);
    configure_common_data(&mut finder, request);
    search(&mut finder, stop_flag, progress_sender)?;

    Ok(similar_groups(
        finder.get_duplicated_music_entries(),
        |entry| {
            let has_tags = !entry.track_title.is_empty() || !entry.track_artist.is_empty();
            ScannedFile {
                similarity: has_tags.then(|| {
                    format!("{} - {}", entry.track_title, entry.track_artist)
                        .trim_end_matches(" - ")
                        .to_string()
                }),
                ..scanned_file(entry)
            }
        },
    ))
}
