use std::sync::Arc;
use std::sync::atomic::AtomicBool;

use crossbeam_channel::Sender;
use czkawka_core::common::progress_data::ProgressData;
use czkawka_core::tools::bad_names::{BadNames, BadNamesParameters, NameIssues};

use crate::models::{FileGroup, ScanRequest, ScannedFile};
use crate::scanners::{configure_common_data, scanned_file, search, single_groups};

pub fn run(
    request: &ScanRequest,
    progress_sender: &Sender<ProgressData>,
    stop_flag: &Arc<AtomicBool>,
) -> Result<Vec<FileGroup>, String> {
    let checked_issues = NameIssues {
        uppercase_extension: request.bad_name_uppercase_extension.unwrap_or(true),
        emoji_used: request.bad_name_emoji.unwrap_or(true),
        space_at_start_or_end: request.bad_name_spaces.unwrap_or(true),
        non_ascii_graphical: request.bad_name_non_ascii.unwrap_or(true),
        restricted_charset_allowed: if request.bad_name_restricted_charset.unwrap_or(false) {
            let chars: Vec<char> = request
                .bad_name_allowed_chars
                .as_deref()
                .unwrap_or("_- .")
                .chars()
                .collect();
            Some(chars)
        } else {
            None
        },
        remove_duplicated_non_alphanumeric: request.bad_name_dedupe_non_alnum.unwrap_or(false),
    };

    let params = BadNamesParameters::new(checked_issues);
    let mut finder = BadNames::new(params);
    configure_common_data(&mut finder, request);
    search(&mut finder, stop_flag, progress_sender)?;

    Ok(single_groups(finder.get_bad_names_files(), |entry| {
        ScannedFile {
            similarity: Some(format!("-> {}", entry.new_name)),
            ..scanned_file(entry)
        }
    }))
}
