use super::{image, sound};
use crate::{error::Error, output::Artifact, session::Session};
use serde_json::Value;
use std::{collections::HashMap, path::PathBuf};

type Paths = HashMap<String, PathBuf>;

impl Session for image::Session {
    fn run(
        &mut self,
        request: &Value,
        progress: &mut dyn FnMut(&str, i64, i64) -> bool,
    ) -> Result<Vec<Artifact>, Error> {
        self.run(request, progress)
    }
}

fn path<'a>(paths: &'a Paths, key: &str) -> Result<&'a str, Error> {
    paths[key]
        .to_str()
        .ok_or_else(|| Error::internal("invalid model path"))
}

fn optional_path<'a>(paths: &'a Paths, key: &str) -> Result<Option<&'a str>, Error> {
    paths.get(key).map(|_| path(paths, key)).transpose()
}

fn loras(request: &Value, paths: &Paths, component: &str) -> Result<Vec<(String, f32)>, Error> {
    request["components"][component]["loras"]
        .as_array()
        .into_iter()
        .flatten()
        .enumerate()
        .map(|(i, lora)| {
            let file = path(paths, &format!("{component}.loras[{i}]"))?;
            Ok((file.to_owned(), lora["strength"].as_f64().unwrap() as f32))
        })
        .collect()
}

pub(crate) fn prepare(
    request: &mut Value,
    paths: &Paths,
    backend: &str,
    active: &mut dyn FnMut() -> bool,
) -> Result<(), Error> {
    let family = request["family"].as_str().unwrap_or("").to_owned();
    let family = family.as_str();
    if let Some(asr) = crate::operations::rules::prepare_component(family)
        .and_then(|component| paths.get(component))
    {
        let inputs = &mut request["inputs"];
        let (slots, key): (Vec<&mut Value>, _) = if family == "fish_drama3" {
            let references = inputs["references"].as_array_mut().into_iter().flatten();
            (
                references.filter(|r| r.get("text").is_none()).collect(),
                "text",
            )
        } else {
            (vec![inputs], "referenceText")
        };
        let files = slots
            .iter()
            .map(|slot| {
                slot["audio"]
                    .as_str()
                    .or(slot["audios"][0].as_str())
                    .map(str::to_owned)
                    .ok_or_else(|| Error::internal("missing reference audio"))
            })
            .collect::<Result<Vec<_>, _>>()?;
        let texts = sound::transcribe(asr, backend, &files, active)?;
        for (slot, text) in slots.into_iter().zip(texts) {
            slot[key] = text.into();
        }
        if !active() {
            return Err(Error::cancelled());
        }
    }
    Ok(())
}

pub(crate) fn load(
    request: &Value,
    paths: &Paths,
    backend: &str,
    upscale_factor: i64,
) -> Result<Box<dyn Session>, Error> {
    let family = request["family"].as_str().unwrap();
    if crate::operations::rules::imaging(family) {
        return Ok(Box::new(super::imaging::ImagingSession::load(
            path(paths, "model")?,
            request,
            backend,
        )?));
    }
    if let Some(layout) = crate::operations::package_files(request) {
        return Ok(Box::new(sound::AudioSession::from_components(
            family, paths, layout, backend,
        )?));
    }
    if family == "seedvr2" {
        return Ok(Box::new(image::seedvr2::VideoUpscaler::new(
            path(paths, "diffusionModel")?,
            path(paths, "vae")?,
            backend,
            upscale_factor,
        )?));
    }
    if matches!(family, "relay_vsr" | "kandinsky_imagesr") {
        return Ok(Box::new(image::upscale::Upscaler::new(
            family,
            path(paths, "diffusionModel")?,
            path(paths, "vae")?,
            backend,
        )?));
    }
    let h3 = family == "minimax_h3";
    let mut files = Vec::new();
    let audio_vae = (!h3).then_some((c"audio_vae_path", "audioVae"));
    for (key, component) in [
        (c"uncond_diffusion_model_path", "uncondDiffusionModel"),
        (c"tokenizer", "tokenizer"),
        (c"embeddings_connectors_path", "embeddingsConnectors"),
    ]
    .into_iter()
    .chain(audio_vae)
    {
        if let Some(file) = optional_path(paths, component)? {
            files.push((key, file));
        }
    }
    if (h3 || matches!(family, "minimax_h3_image" | "ltx2")) && !backend.starts_with("cpu") {
        // GiB of weights kept in RAM, which otherwise grow until 1 GiB is free.
        files.push((c"max_ram", "24"));
    }
    Ok(Box::new(image::Session::load(
        path(paths, "diffusionModel")?,
        path(paths, "llm")?,
        path(paths, "vae")?,
        optional_path(paths, "audioVae")?.filter(|_| h3),
        &image::Loras {
            dit: loras(request, paths, "diffusionModel")?,
            text: loras(request, paths, "llm")?,
        },
        &files,
        backend,
    )?))
}
