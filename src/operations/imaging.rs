/// The families that imaging.cpp runs, with the GGUF architectures of each.
const ARCHITECTURES: [(&str, &[&str]); 30] = [
    ("moge2", &["moge-2-vitl-normal"]),
    ("moge3", &["moge-3-vitl"]),
    (
        "depth_anything3",
        &[
            "depth-anything-3-small",
            "depth-anything-3-base",
            "depth-anything-3-small-video",
        ],
    ),
    ("ben2", &["ben2-base"]),
    (
        "birefnet",
        &["birefnet", "birefnet-lite", "birefnet-matting"],
    ),
    ("vitmatte", &["vitmatte-small-composition-1k"]),
    ("sam", &["sam-vit-base"]),
    ("sam2_1", &["sam2.1-hiera-tiny-video", "sam2.1-hiera-tiny"]),
    ("sam3", &["sam3"]),
    ("sam3_1", &["sam3.1-video", "sam3"]),
    ("rf_detr", &["rf-detr-nano"]),
    ("anyline", &["anyline"]),
    ("lama", &["big-lama"]),
    (
        "realesrgan",
        &["realesr-general-x4v3", "realesr-animevideov3"],
    ),
    (
        "real_cugan",
        &["real-cugan-x2-conservative", "real-cugan-x4-conservative"],
    ),
    // The width64 checkpoints diverge on large images, in PyTorch too.
    ("nafnet", &["nafnet-sidd-width32", "nafnet-gopro-width32"]),
    ("siglip2", &["siglip2"]),
    ("dinov2", &["dinov2-small"]),
    ("rife", &["rife-4.26"]),
    ("fgt", &["fgt-lafc"]),
    ("transnet2", &["transnetv2"]),
    (
        "video_depth_anything",
        &[
            "video-depth-anything-small",
            "metric-video-depth-anything-small",
        ],
    ),
    ("videoprism", &["videoprism-lvt-base"]),
    ("ddcolor", &["ddcolor-tiny"]),
    ("rtmw", &["rtmw-l-384"]),
    ("dwpose", &["dwpose-l-384"]),
    ("yunet", &["yunet"]),
    ("git", &["git-base-coco", "git-base-vatex"]),
    ("videomae", &["videomae-base-kinetics"]),
    ("cotracker3", &["cotracker3-offline"]),
];

/// Whether imaging.cpp runs the family.
pub(crate) fn runs(family: &str) -> bool {
    ARCHITECTURES.iter().any(|(name, _)| *name == family)
}

#[cfg(feature = "native")]
pub(crate) fn loads(family: &str, architecture: &str) -> bool {
    ARCHITECTURES
        .iter()
        .any(|(name, architectures)| *name == family && architectures.contains(&architecture))
}

#[test]
fn every_family_is_registered() {
    for (family, _) in ARCHITECTURES {
        let mut operations = super::operations().iter();
        assert!(operations.any(|o| o.family == family), "{family}");
    }
}
