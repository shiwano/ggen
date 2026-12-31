use super::{sample, set_inputs, support};
use ggen::error::Code;
use ggen::operations::{published, validate};
use serde_json::{Value, json};

#[test]
fn krea2_defaults_match_the_registry() {
    let kind = "krea2/image.generate";
    let normalized = validate(&sample(&json!(kind)), &[]).unwrap();
    let registry = published();
    let operation = (registry["operations"].as_array().unwrap().iter())
        .find(|operation| operation["kind"] == kind)
        .unwrap();
    for (name, spec) in operation["inputs"].as_object().unwrap() {
        if let Some(default) = spec.get("default") {
            assert_eq!(&normalized["inputs"][name], default);
        }
    }
}

#[test]
fn krea2_rejects_invalid_inputs_before_loading() {
    for (group, key, value) in [
        ("inputs", "width", json!(257)),
        ("inputs", "height", json!(8192)),
        ("inputs", "image", json!({"upload":"missing"})),
        ("inputs", "seed", json!(0.5)),
        ("inputs", "steps", json!(0)),
        ("inputs", "scheduler", json!("unknown")),
        ("components", "vae", json!({"file":"../outside"})),
    ] {
        let mut body = support::request("krea2-image-generate");
        body[group][key] = value;
        assert_eq!(
            validate(&body, &[]).unwrap_err().code.as_str(),
            "INPUT_INVALID"
        );
    }
}

#[test]
fn schedulers_reject_steps_the_engine_cannot_schedule() {
    let mut body = sample(&json!("krea2/image.generate"));
    for (scheduler, steps, field) in [
        ("karras", 1, Some("inputs.steps")),
        ("exponential", 1, Some("inputs.steps")),
        ("karras", 2, None),
        ("lcm", 50, None),
        ("lcm", 51, Some("inputs.steps")),
        ("smoothstep", 77, None),
        ("smoothstep", 78, Some("inputs.steps")),
        ("simple", 1, None),
        ("simple", 1000, None),
        ("simple", 1001, Some("inputs.steps")),
    ] {
        body["inputs"]["scheduler"] = json!(scheduler);
        body["inputs"]["steps"] = json!(steps);
        assert_eq!(
            validate(&body, &[]).err().and_then(|e| e.field).as_deref(),
            field,
            "{scheduler} {steps}"
        );
    }
}

#[test]
fn anyline_bounds_are_in_order() {
    let mut body = sample(&json!("anyline/image.lineart"));
    for (lower, upper, field) in [
        (200, 100, Some("inputs.lowerBound")),
        (100, 100, None),
        (0, 255, None),
    ] {
        set_inputs(&mut body, json!({"lowerBound": lower, "upperBound": upper}));
        assert_eq!(
            validate(&body, &[]).err().and_then(|e| e.field).as_deref(),
            field
        );
    }
}

#[test]
fn ideogram4_prompt_is_a_json_caption() {
    let mut request = support::request("ideogram4-image-generate");
    for prompt in [
        "A white ceramic teapot.",
        "[]",
        r#"{"high_level_description":"A teapot."}"#,
        r#"{"compositional_deconstruction":"A teapot."}"#,
    ] {
        request["inputs"]["prompt"] = json!(prompt);
        assert_eq!(
            validate(&request, &[]).unwrap_err().field.unwrap(),
            "inputs.prompt",
            "{prompt}"
        );
    }
    request["inputs"]["prompt"] =
        json!(r#"{"compositional_deconstruction":{"background":"","elements":[]}}"#);
    validate(&request, &[]).unwrap();
}

#[test]
fn qwen_image2_1_requires_dimensions_in_multiples_of_32() {
    for example in ["qwen_image2_1-image-generate", "qwen_image2_1-image-edit"] {
        let mut body = support::request(example);
        body["inputs"]["width"] = json!(272);
        assert_eq!(
            validate(&body, &[]).unwrap_err().field.as_deref(),
            Some("inputs.width")
        );
    }
}

#[test]
fn fibo2_rejects_references_beyond_the_context_before_loading() {
    let example = support::request("fibo2-image-edit");
    let image = json!({"upload": "image"});
    for (width, height, images, field) in [
        (1536, 1536, 1, None),
        (2048, 2016, 1, None),
        (2048, 2048, 1, Some("inputs.images")),
        (4096, 4096, 1, Some("inputs.images")),
        (4096, 4096, 3, None),
    ] {
        let mut body = example.clone();
        body["inputs"]["width"] = json!(width);
        body["inputs"]["height"] = json!(height);
        body["inputs"]["images"] = json!(vec![image.clone(); images]);
        assert_eq!(
            validate(&body, &[]).err().and_then(|e| e.field).as_deref(),
            field,
            "{width}x{height} {images}"
        );
    }
}

#[test]
fn sam_takes_points_or_a_box() {
    let request = support::request("sam-image-segment");
    validate(&request, &[]).unwrap();
    let subject = |fields: Value| {
        let mut request = request.clone();
        for key in ["points", "box"] {
            request["inputs"].as_object_mut().unwrap().remove(key);
        }
        set_inputs(&mut request, fields);
        request
    };
    let mut request = subject(json!({}));
    assert_eq!(
        validate(&request, &[]).unwrap_err().field.unwrap(),
        "inputs.points"
    );
    request = subject(json!({"box": {"x0": 4, "y0": 0, "x1": 4, "y1": 8}}));
    assert_eq!(
        validate(&request, &[]).unwrap_err().field.unwrap(),
        "inputs.box"
    );
    request = subject(json!({"box": {"x0": 0, "y0": 0, "x1": 4, "y1": 8}}));
    validate(&request, &[]).unwrap();
    for fields in [
        json!({"points": [{"x": -1, "y": 0}]}),
        json!({"points": [{"x": 0, "y": 0, "label": 1}]}),
        json!({"points": [{"x": 0, "y": 0, "foreground": 1}]}),
        json!({"box": {"x0": 0, "y0": 0, "x1": 4}}),
        json!({"points": vec![json!({"x": 0, "y": 0}); 257]}),
    ] {
        request = subject(fields);
        assert_eq!(
            validate(&request, &[]).unwrap_err().code,
            Code::InputInvalid
        );
    }
}

#[test]
fn sam3_takes_a_prompt_of_up_to_512_bytes() {
    for request in [
        "sam3-image-segment",
        "sam3_1-image-segment",
        "sam3_1-video-segment",
    ] {
        let mut request = support::request(request);
        request["inputs"]["prompt"] = json!("a".repeat(512));
        validate(&request, &[]).unwrap();
        request["inputs"]["prompt"] = json!("a".repeat(513));
        assert_eq!(
            validate(&request, &[]).unwrap_err().field.unwrap(),
            "inputs.prompt"
        );
    }
}

#[test]
fn pose_takes_up_to_300_boxes() {
    let mut request = support::request("rtmw-image-pose");
    let normalized = validate(&request, &[]).unwrap();
    assert_eq!(normalized["formats"], json!({"poses": "json"}));
    let region = json!({"x0": 0, "y0": 0, "x1": 4, "y1": 8});
    request["inputs"]["boxes"] = json!(vec![region.clone(); 300]);
    validate(&request, &[]).unwrap();
    for (boxes, field) in [
        (json!([]), "inputs.boxes"),
        (json!(vec![region.clone(); 301]), "inputs.boxes"),
        (json!([{"x0": 0, "y0": 0, "x1": 4}]), "inputs.boxes"),
        (
            json!([region, {"x0": 4, "y0": 0, "x1": 4, "y1": 8}]),
            "inputs.boxes[1]",
        ),
    ] {
        request["inputs"]["boxes"] = boxes;
        assert_eq!(validate(&request, &[]).unwrap_err().field.unwrap(), field);
    }
}

#[test]
fn imaging_estimates_default_to_float_rasters() {
    let request = support::request("moge3-image-geometry");
    assert_eq!(
        validate(&request, &[]).unwrap()["formats"],
        json!({"raster": "f32"})
    );
    let mut request = support::request("siglip2-image-embed");
    assert_eq!(
        validate(&request, &[]).unwrap()["formats"],
        json!({"embedding": "json"})
    );
    request["formats"] = json!({"image": "png"});
    assert_eq!(
        validate(&request, &[]).unwrap_err().field.unwrap(),
        "formats.image"
    );
    let mut request = support::request("rf_detr-image-detect");
    assert_eq!(
        validate(&request, &[]).unwrap()["formats"],
        json!({"detections": "json"})
    );
    request["inputs"]["scoreThreshold"] = json!(1.5);
    assert_eq!(
        validate(&request, &[]).unwrap_err().field.unwrap(),
        "inputs.scoreThreshold"
    );
}
