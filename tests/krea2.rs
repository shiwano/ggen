use ggen::operations::{operations, validate};
use serde_json::{Value, json};

fn request() -> Value {
    let model = json!({"file":"model.bin","url":"https://example.com/model.bin"});
    json!({
        "kind":"krea2/image.generate",
        "components":{"diffusionModel":model,"llm":model,"vae":model},
        "inputs":{"width":1280,"height":720,"prompt":"a cat"},
        "params":{"seed":1234567}
    })
}

#[test]
fn defaults_match_registry() {
    let normalized = validate(&request(), &[]).unwrap();
    for (name, spec) in operations()["operations"][0]["params"].as_object().unwrap() {
        if let Some(default) = spec.get("default") {
            assert_eq!(&normalized["params"][name], default);
        }
    }
}

#[test]
fn rejects_invalid_inputs_before_model_loading() {
    for (group, key, value) in [
        ("inputs", "width", json!(257)),
        ("inputs", "height", json!(8192)),
        ("inputs", "image", json!({"upload":"missing"})),
        ("params", "seed", json!(0.5)),
        ("params", "steps", json!(0)),
        ("params", "scheduler", json!("unknown")),
        ("components", "vae", json!({"file":"../outside"})),
    ] {
        let mut body = request();
        body[group][key] = value;
        assert_eq!(
            validate(&body, &[]).unwrap_err().code.as_str(),
            "INPUT_INVALID"
        );
    }
}

#[test]
fn local_weights_must_exist() {
    let mut body = request();
    body["components"]["llm"] = json!({"file":"missing"});
    assert_eq!(
        validate(&body, &[]).unwrap_err().code.as_str(),
        "MODEL_UNAVAILABLE"
    );
}
