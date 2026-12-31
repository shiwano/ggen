use super::{sample, support};
use ggen::error::Code;
use ggen::operations::{published, validate, validate_with_hosts};
use serde_json::{Value, json};
use std::fs;

#[test]
fn loras_nest_under_their_target_model() {
    let dir = tempfile::tempdir().unwrap();
    let dirs = [dir.path().to_owned()];
    fs::write(dir.path().join("turbo.safetensors"), b"").unwrap();
    let schema = support::validator("JobRequest", false);
    let example = support::request("minimax_h3.ref2va-video-generate");
    let defaults = validate(&example, &dirs).unwrap()["components"].clone();
    let with = |components: Value| {
        let mut body = example.clone();
        body["components"] = components;
        body
    };
    let lora = json!({"file": "turbo.safetensors"});

    let body = with(json!({"diffusionModel": {"loras": [lora]}}));
    assert!(schema.is_valid(&body));
    let normalized = validate(&body, &dirs).unwrap()["components"].clone();
    assert_eq!(
        normalized["diffusionModel"]["file"],
        defaults["diffusionModel"]["file"]
    );
    assert_eq!(
        normalized["diffusionModel"]["url"],
        defaults["diffusionModel"]["url"]
    );
    assert_eq!(
        normalized["diffusionModel"]["loras"],
        json!([{"file": "turbo.safetensors", "strength": 1.0}])
    );
    assert_eq!(normalized["llm"], defaults["llm"]);

    let body = with(json!({"llm": {"loras": [{"file": "turbo.safetensors", "strength": 0.5}]}}));
    assert!(schema.is_valid(&body));
    assert_eq!(
        validate(&body, &dirs).unwrap()["components"]["llm"]["loras"][0]["strength"],
        0.5
    );

    assert!(
        validate(&with(json!({"diffusionModel": {"loras": []}})), &dirs).unwrap()["components"]
            ["diffusionModel"]
            .get("loras")
            .is_none()
    );

    for (components, field) in [
        (json!({"vae": {"loras": [lora]}}), "components.vae.loras"),
        (
            json!({"diffusionModel": {"loras": [{"strength": 1.0}]}}),
            "components.diffusionModel.loras[0].file",
        ),
        (
            json!({"diffusionModel": {"loras": [{"file": "turbo.safetensors", "strength": "1"}]}}),
            "components.diffusionModel.loras[0].strength",
        ),
        (
            json!({"diffusionModel": {"loras": lora}}),
            "components.diffusionModel.loras",
        ),
        (
            json!({"diffusionModel": {"url": "https://example.com/dit.safetensors"}}),
            "components.diffusionModel.url",
        ),
        (
            json!({"diffusionModel": {"loras": [{"file": "missing.safetensors"}]}}),
            "components.diffusionModel.loras[0]",
        ),
        (
            json!({"diffusionModel": {"path": "dit.safetensors"}}),
            "components.diffusionModel.path",
        ),
        (
            json!({"diffusionModel": {"loras": [{"file": "turbo.safetensors", "scale": 0.5}]}}),
            "components.diffusionModel.loras[0].scale",
        ),
    ] {
        assert_eq!(
            validate(&with(components), &dirs)
                .unwrap_err()
                .field
                .unwrap(),
            field
        );
    }
    for components in [
        json!({"diffusionModel": {"loras": [{"strength": 1.0}]}}),
        json!({"diffusionModel": {"loras": [{"file": "turbo.safetensors", "strength": "1"}]}}),
        json!({"diffusionModel": {"loras": lora}}),
        json!({"diffusionModel": {"url": "https://example.com/dit.safetensors"}}),
        json!({"vae": {"loras": [lora]}}),
        json!({"diffusionModel": {"path": "dit.safetensors"}}),
        json!({"diffusionModel": {"loras": [{"file": "turbo.safetensors", "scale": 0.5}]}}),
    ] {
        assert!(!schema.is_valid(&with(components)));
    }
}

#[test]
fn default_loras_apply_until_replaced() {
    let dir = tempfile::tempdir().unwrap();
    for file in ["dit.safetensors", "style.safetensors"] {
        std::fs::write(dir.path().join(file), b"weights").unwrap();
    }
    let registry = published();
    let kind = "minimax_h3/video.generate";
    let operation = registry["operations"]
        .as_array()
        .unwrap()
        .iter()
        .find(|operation| operation["kind"] == kind)
        .unwrap();
    let default = &operation["components"]["diffusionModel"]["default"];
    let mut turbo = default["loras"].clone();
    turbo[0]["strength"] = json!(1.0);
    let mut style = json!({"file": "style.safetensors"});
    let request = |components: Value| {
        json!({"kind": kind, "components": components,
            "inputs": {"prompt": "a", "width": 64, "height": 32}})
    };
    let fetch = |components: Value| json!({"kind": "fetch", "model": {"kind": kind, "components": components}});
    let dirs = [dir.path().to_path_buf()];
    let model = |body: &Value| {
        let body = validate(body, &dirs).unwrap();
        let components = body
            .get("components")
            .unwrap_or(&body["model"]["components"]);
        components["diffusionModel"].clone()
    };
    for components in [json!({}), json!({"diffusionModel": {}})] {
        for body in [request(components.clone()), fetch(components)] {
            let model = model(&body);
            assert_eq!(model["file"], default["file"]);
            assert_eq!(model["loras"], turbo);
        }
    }
    let replaced = json!({"diffusionModel": {"loras": [style]}});
    style["strength"] = json!(1.0);
    for body in [request(replaced.clone()), fetch(replaced)] {
        let model = model(&body);
        assert_eq!(model["file"], default["file"]);
        assert_eq!(model["loras"], json!([style]));
    }
    for (given, file) in [
        (json!({"loras": []}), &default["file"]),
        (
            json!({"file": "dit.safetensors"}),
            &json!("dit.safetensors"),
        ),
    ] {
        let components = json!({"diffusionModel": given});
        for body in [request(components.clone()), fetch(components)] {
            let model = model(&body);
            assert_eq!(&model["file"], file);
            assert!(model.get("loras").is_none());
        }
    }
}

#[test]
fn a_fetch_takes_the_components_of_its_kind() {
    let schema = support::validator("JobRequest", false);
    let lora = json!({"loras": []});
    for (components, valid) in [
        (json!({}), true),
        (json!({"diffusionModel": lora, "vae": {}}), true),
        (json!({"vae": lora}), false),
        (json!({"unknown": {}}), false),
    ] {
        let body = json!({"kind": "fetch",
            "model": {"kind": "krea2/image.generate", "components": components}});
        assert_eq!(validate(&body, &[]).is_ok(), valid, "{body}");
        assert_eq!(schema.is_valid(&body), valid, "{body}");
    }
}

#[test]
fn download_hosts_restrict_every_url() {
    let dir = tempfile::tempdir().unwrap();
    let dirs = [dir.path().to_owned()];
    let example = support::request("krea2-image-generate");
    let hosts = ["HuggingFace.co".to_owned()];
    validate_with_hosts(&example, &dirs, &hosts).unwrap();
    let other = ["example.com".to_owned()];
    assert_eq!(
        validate_with_hosts(&example, &dirs, &other)
            .unwrap_err()
            .field
            .as_deref(),
        Some("components.diffusionModel.url")
    );
    let mut body = support::with_default_components(example);
    for component in body["components"].as_object_mut().unwrap().values_mut() {
        let file = dir.path().join(component["file"].as_str().unwrap());
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(file, []).unwrap();
    }
    body["components"]["llm"]["url"] = json!("https://example.com:8443/llm.safetensors");
    assert_eq!(
        validate_with_hosts(&body, &dirs, &hosts)
            .unwrap_err()
            .field
            .as_deref(),
        Some("components.llm.url")
    );
    validate_with_hosts(
        &body,
        &dirs,
        &["example.com".into(), "huggingface.co".into()],
    )
    .unwrap();
}

#[test]
fn local_weights_must_exist() {
    let mut body = support::request("krea2-image-generate");
    body["components"]["llm"] = json!({"file":"missing"});
    assert_eq!(
        validate(&body, &[]).unwrap_err().code.as_str(),
        "MODEL_UNAVAILABLE"
    );
}

#[test]
fn a_model_dir_that_cannot_be_read_is_unavailable() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("file");
    fs::write(&file, []).unwrap();
    let mut body = sample(&json!("krea2/image.generate"));
    body["components"] = json!({"vae": {"file": "dir/vae.safetensors"}});
    let error = validate(&body, &[file]).unwrap_err();
    assert_eq!(error.code, Code::ModelUnavailable);
    assert!(error.field.unwrap().starts_with("components."));

    #[cfg(unix)]
    {
        let models = dir.path().join("models");
        fs::create_dir(&models).unwrap();
        std::os::unix::fs::symlink(dir.path(), models.join("dir")).unwrap();
        let error = validate(&body, &[models]).unwrap_err();
        assert_eq!(error.code, Code::InputInvalid, "a link leads outside");
        assert_eq!(error.field.as_deref(), Some("components.vae.file"));
    }
}
