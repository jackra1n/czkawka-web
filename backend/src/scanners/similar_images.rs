use std::sync::Arc;
use std::sync::atomic::AtomicBool;

use crossbeam_channel::Sender;
use czkawka_core::common::progress_data::ProgressData;
use czkawka_core::re_exported::{FilterType, HashAlg};
use czkawka_core::tools::similar_images::core::get_string_from_similarity;
use czkawka_core::tools::similar_images::{
    GeometricInvariance, SimilarImages, SimilarImagesParameters,
};

use crate::models::{FileGroup, ScanRequest, ScannedFile};
use crate::scanners::{configure_common_data, scanned_file, search, similar_groups};

fn parse_hash_alg(s: &str) -> Result<HashAlg, String> {
    match s.to_lowercase().as_str() {
        "mean" => Ok(HashAlg::Mean),
        "gradient" => Ok(HashAlg::Gradient),
        "blockhash" => Ok(HashAlg::Blockhash),
        "vertgradient" | "vert_gradient" | "vert gradient" => Ok(HashAlg::VertGradient),
        "doublegradient" | "double_gradient" | "double gradient" => Ok(HashAlg::DoubleGradient),
        "median" => Ok(HashAlg::Median),
        _ => Err(format!("Unknown hash algorithm: {s}")),
    }
}

fn parse_filter_type(s: &str) -> Result<FilterType, String> {
    match s.to_lowercase().as_str() {
        "lanczos3" => Ok(FilterType::Lanczos3),
        "nearest" => Ok(FilterType::Nearest),
        "triangle" => Ok(FilterType::Triangle),
        "gaussian" => Ok(FilterType::Gaussian),
        "catmullrom" | "catmull_rom" | "catmull rom" => Ok(FilterType::CatmullRom),
        _ => Err(format!("Unknown resize filter: {s}")),
    }
}

pub fn run(
    request: &ScanRequest,
    progress_sender: &Sender<ProgressData>,
    stop_flag: &Arc<AtomicBool>,
) -> Result<Vec<FileGroup>, String> {
    let hash_alg = request
        .hash_alg
        .as_deref()
        .map(parse_hash_alg)
        .transpose()?
        .unwrap_or(HashAlg::Gradient);

    let hash_size = request.hash_size.unwrap_or(16);
    if ![8, 16, 32, 64].contains(&hash_size) {
        return Err(format!(
            "Invalid hash size: {hash_size}. Must be 8, 16, 32, or 64."
        ));
    }

    let image_filter = request
        .resize_filter
        .as_deref()
        .map(parse_filter_type)
        .transpose()?
        .unwrap_or(FilterType::Lanczos3);

    let max_difference = request.similarity.unwrap_or(5).min(40);

    let params = SimilarImagesParameters::new(
        max_difference,
        hash_size,
        hash_alg,
        image_filter,
        false,
        false,
        GeometricInvariance::Off,
    );

    let mut finder = SimilarImages::new(params);
    configure_common_data(&mut finder, request);
    search(&mut finder, stop_flag, progress_sender)?;

    Ok(similar_groups(finder.get_similar_images(), |entry| {
        ScannedFile {
            dimensions: (entry.width > 0 && entry.height > 0)
                .then(|| format!("{}x{}", entry.width, entry.height)),
            similarity: Some(get_string_from_similarity(entry.difference, hash_size)),
            ..scanned_file(entry)
        }
    }))
}
