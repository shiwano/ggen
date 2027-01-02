use crate::error::Error;
use crate::operations::{FETCH, Operation, lookup, rules, validate_with};
use crate::server::{
    media::{self, Retained},
    uploads::{Upload, Uploads},
};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{path::PathBuf, sync::Arc};

/// A valid request with its defaults, and what it runs as.
pub(super) struct Prepared {
    pub kind: String,
    pub resolved: Value,
    pub request: Value,
    pub config: String,
    /// Whether the engine prepares the request with a model of its own.
    pub prepares: bool,
    pub fetch: bool,
    pub upscale_factor: i64,
    /// The uploads the request references, each with a field that does.
    pub uploads: Vec<(Arc<Upload>, String)>,
    pub retained: Retained,
}

impl Prepared {
    pub fn new(
        body: &Value,
        dirs: &[PathBuf],
        hosts: Option<&[String]>,
        uploads: Option<&Uploads>,
    ) -> Result<Self, Error> {
        let resolved = validate_with(body, dirs, hosts)?;
        let kind = resolved["kind"].as_str().unwrap().to_owned();
        if kind == FETCH {
            Ok(Self::fetch(kind, resolved))
        } else {
            Self::operation(kind, resolved, uploads)
        }
    }

    fn fetch(kind: String, resolved: Value) -> Self {
        let operation = lookup(resolved["model"]["kind"].as_str().unwrap()).unwrap();
        let request = json!({
            "family": operation.family,
            "components": resolved["model"]["components"],
            "verify": resolved["verify"],
        });
        Self {
            config: config(operation, &request, 0),
            prepares: prepares(&request),
            kind,
            resolved,
            request,
            fetch: true,
            upscale_factor: 0,
            uploads: Vec::new(),
            retained: Retained::default(),
        }
    }

    fn operation(
        kind: String,
        mut resolved: Value,
        uploads: Option<&Uploads>,
    ) -> Result<Self, Error> {
        let operation = lookup(&kind).unwrap();
        let family = operation.family.as_str();
        let variant = operation.variant.as_deref();
        let mut request = resolved.clone();
        request["family"] = family.into();
        if let Some(variant) = variant {
            request["variant"] = variant.into();
        }
        request["operation"] = operation.operation.as_str().into();
        let media = media::resolve(&mut request, &operation.inputs, uploads)?;
        if family == "minimax_h3" && rules::h3_takes_references(variant) {
            rules::check_videos(&request)?;
        }
        media::check_vorbis(&request)?;
        media::check_audio(&request)?;
        rules::resolve_frames(&mut request)?;
        resolved["formats"] = request["formats"].clone();
        let upscale_factor = rules::upscale_factor(family, &request, media.video_size)?;
        rules::check_output_size(family, &request, media.image_size, media.video_size)?;
        rules::check_video_masks(&request, media.video_size, media.mask_size)?;
        rules::check_images(family, &request, &media.image_sizes)?;
        Ok(Self {
            config: config(operation, &request, upscale_factor),
            prepares: prepares(&request),
            kind,
            resolved,
            request,
            fetch: false,
            upscale_factor,
            retained: media.retained(),
            uploads: media.uploads,
        })
    }
}

fn prepares(request: &Value) -> bool {
    let family = request["family"].as_str().unwrap();
    let components = request["components"].as_object().unwrap();
    components
        .keys()
        .any(|key| rules::prepares_request(family, key))
}

/// The ID of the model configuration, which jobs that can share a session have in common.
fn config(operation: &Operation, request: &Value, upscale_factor: i64) -> String {
    fn weight(c: &Value) -> (&Value, Option<String>) {
        (
            &c["file"],
            c["sha256"].as_str().map(str::to_ascii_lowercase),
        )
    }
    let (family, variant) = (&operation.family, &operation.variant);
    let components = request["components"].as_object().unwrap();
    let files: Vec<_> = components
        .iter()
        .filter(|(key, _)| !rules::prepares_request(family, key))
        .map(|(k, c)| {
            let loras = c["loras"].as_array().map(|l| {
                l.iter()
                    .map(|l| (weight(l), &l["strength"]))
                    .collect::<Vec<_>>()
            });
            (k, weight(c), loras)
        })
        .collect();
    // A session of audio.cpp runs one task.
    let task = operation
        .components
        .get("model")
        .and_then(|model| model.package_file.as_ref())
        .map(|_| &operation.operation);
    format!(
        "{:x}",
        Sha256::digest(json!([family, variant, files, upscale_factor, task]).to_string())
    )
}

#[test]
fn operations_share_a_session_except_in_audio_cpp() {
    let shared = |first: &str, second: &str| {
        let request = json!({"components": {"model": {"file": "model.gguf"}}});
        let config = |kind| config(lookup(kind).unwrap(), &request, 0);
        config(first) == config(second)
    };
    assert!(shared("rf_detr/image.detect", "rf_detr/video.track"));
    assert!(!shared(
        "cosyvoice3/audio.speech",
        "cosyvoice3/audio.revoice"
    ));
}
