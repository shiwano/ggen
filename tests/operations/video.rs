use super::{sample, set_inputs, support};
use ggen::operations::validate;
use serde_json::json;

#[test]
fn seedvr2_rejects_invalid_params_before_loading() {
    let example = support::request("seedvr2-video-upscale");
    for (param, value) in [("temporalChunkSize", 4), ("windowSize", 1)] {
        let mut body = example.clone();
        body["inputs"][param] = json!(value);
        assert_eq!(
            validate(&body, &[]).unwrap_err().field.unwrap(),
            format!("inputs.{param}")
        );
    }
}

#[test]
fn seedvr2_temporal_chunk_size_errors_name_the_nearest_sizes() {
    let mut body = support::request("seedvr2-video-upscale");
    for (size, message) in [
        (1, None),
        (5, None),
        (2, Some("must be 4n + 1, such as 1 or 5")),
        (8, Some("must be 4n + 1, such as 5 or 9")),
    ] {
        body["inputs"]["temporalChunkSize"] = json!(size);
        let error = validate(&body, &[]).err().map(|e| e.to_string());
        assert_eq!(error.is_some(), message.is_some(), "{size}");
        if let (Some(error), Some(message)) = (error, message) {
            assert!(error.contains(message), "{error}");
        }
    }
}

#[test]
fn ltx2_length_is_8n_plus_1() {
    let mut body = support::request("ltx2-video-generate");
    for (length, valid) in [(1, true), (9, true), (121, true), (8, false), (120, false)] {
        body["inputs"]["length"] = json!(length);
        assert_eq!(
            validate(&body, &[]).err().and_then(|e| e.field).as_deref(),
            (!valid).then_some("inputs.length"),
            "{length}"
        );
    }
}

#[test]
fn minimax_h3_length_is_17n_plus_5() {
    for model in [
        "minimax_h3",
        "minimax_h3:base",
        "minimax_h3:ref2va",
        "minimax_h3:ref2va_base",
    ] {
        let mut body = sample(&json!(format!("{model}/video.generate")));
        for (length, message) in [
            (5, None),
            (22, None),
            (124, None),
            (1, Some("must be 17n + 5, such as 5")),
            (120, Some("must be 17n + 5, such as 107 or 124")),
        ] {
            body["inputs"]["length"] = json!(length);
            let error = validate(&body, &[]).err();
            assert_eq!(error.is_some(), message.is_some(), "{model} {length}");
            if let (Some(error), Some(message)) = (error, message) {
                assert_eq!(error.field.as_deref(), Some("inputs.length"));
                assert!(error.to_string().contains(message), "{error}");
            }
        }
    }
}

#[test]
fn video_duration_resolves_to_a_length() {
    for (kind, inputs, length) in [
        ("minimax_h3", json!({"duration": 0.2}), 5),
        ("minimax_h3", json!({"duration": 5}), 124),
        ("minimax_h3", json!({"duration": 124. / 24.}), 124),
        ("minimax_h3", json!({}), 124),
        ("minimax_h3:base", json!({"duration": 5}), 124),
        ("minimax_h3:ref2va", json!({"duration": 5}), 124),
        ("minimax_h3:ref2va_base", json!({"duration": 5}), 124),
        ("ltx2", json!({"duration": 0.01}), 1),
        ("ltx2", json!({"duration": 5}), 121),
        ("ltx2", json!({"duration": 5, "fps": 25}), 129),
        ("ltx2", json!({}), 121),
        ("ltx2:base", json!({"duration": 5}), 121),
    ] {
        let mut body = sample(&json!(format!("{kind}/video.generate")));
        body["inputs"].as_object_mut().unwrap().remove("length");
        set_inputs(&mut body, inputs);
        let request = validate(&body, &[]).unwrap();
        assert_eq!(request["inputs"]["length"], length, "{body}");
        assert!(request["inputs"].get("duration").is_none());
    }
}

#[test]
fn video_duration_is_rejected_with_a_length_or_out_of_range() {
    for kind in ["minimax_h3/video.generate", "ltx2/video.generate"] {
        for inputs in [
            json!({"duration": 5, "length": 121}),
            json!({"duration": 0}),
            json!({"duration": 1e9}),
        ] {
            let mut body = sample(&json!(kind));
            body["inputs"].as_object_mut().unwrap().remove("length");
            set_inputs(&mut body, inputs);
            assert_eq!(
                validate(&body, &[]).unwrap_err().field.as_deref(),
                Some("inputs.duration"),
                "{body}"
            );
        }
    }
}

#[test]
fn guide_frames_are_checked_against_the_duration() {
    let mut body = sample(&json!("minimax_h3:ref2va/video.generate"));
    body["inputs"].as_object_mut().unwrap().remove("length");
    body["inputs"]["duration"] = json!(5);
    for (frame, valid) in [(123, true), (124, false)] {
        body["inputs"]["guideImages"] = json!([{"frame": frame, "upload": "0".repeat(64)}]);
        assert_eq!(validate(&body, &[]).is_ok(), valid, "{frame}");
    }
}

#[test]
fn h3_reference_size_defaults_to_match_and_accepts_max() {
    let mut request = support::request("minimax_h3.ref2va-video-generate");
    assert_eq!(
        validate(&request, &[]).unwrap()["inputs"]["refImageSize"],
        "match"
    );
    request["inputs"]["refImageSize"] = json!("max");
    assert_eq!(
        validate(&request, &[]).unwrap()["inputs"]["refImageSize"],
        "max"
    );
    request["inputs"]["refImageSize"] = json!("invalid");
    assert_eq!(
        validate(&request, &[]).unwrap_err().field.unwrap(),
        "inputs.refImageSize"
    );
}

#[test]
fn h3_rejects_unusable_references_before_loading() {
    let example = support::request("minimax_h3.ref2va-video-generate");
    let frames = |count: usize| vec![json!({"upload": "frame"}); count];
    let guide = |frame: i64| json!([{"upload": "guide", "frame": frame}]);
    for (group, key, value, field) in [
        ("inputs", "fps", json!(30), Some("inputs.fps")),
        ("inputs", "guideImages", guide(21), None),
        (
            "inputs",
            "guideImages",
            guide(22),
            Some("inputs.guideImages"),
        ),
        (
            "inputs",
            "guideAudios",
            guide(22),
            Some("inputs.guideAudios"),
        ),
        (
            "inputs",
            "videos",
            json!([{"fps": 24, "frames": frames(5)}]),
            None,
        ),
        (
            "inputs",
            "videos",
            json!([{"fps": 24, "frames": frames(5)}, {"fps": 24, "frames": frames(4)}]),
            Some("inputs.videos[1].frames"),
        ),
        (
            "inputs",
            "videos",
            json!([{"fps": 60, "frames": frames(10)}]),
            Some("inputs.videos[0].frames"),
        ),
    ] {
        let mut body = example.clone();
        body["inputs"]["guideImages"] = guide(0);
        body["inputs"]["videos"] = json!([]);
        body["inputs"]["length"] = json!(22);
        body[group][key] = value;
        let field = field.map(str::to_owned);
        assert_eq!(validate(&body, &[]).err().and_then(|e| e.field), field);
    }
}

#[test]
fn rife_takes_cuts_from_the_second_frame_on() {
    let mut request = support::request("rife-video-interpolate");
    assert_eq!(
        validate(&request, &[]).unwrap()["inputs"]["cuts"],
        json!([])
    );
    request["inputs"]["cuts"] = json!([1, 2.0]);
    assert_eq!(
        validate(&request, &[]).unwrap()["inputs"]["cuts"],
        json!([1, 2])
    );
    for cuts in [json!([0]), json!([1.5]), json!(["1"]), json!(1)] {
        request["inputs"]["cuts"] = cuts;
        assert_eq!(
            validate(&request, &[]).unwrap_err().field.unwrap(),
            "inputs.cuts"
        );
    }
}

#[test]
fn fgt_takes_track_ids_of_up_to_255() {
    let mut request = support::request("fgt-video-inpaint");
    let inputs = &validate(&request, &[]).unwrap()["inputs"];
    assert_eq!(inputs["trackIds"], json!([]));
    assert_eq!(inputs["maskGrow"], 8);
    request["inputs"]["trackIds"] = json!([1, 255]);
    assert!(validate(&request, &[]).is_ok());
    for (ids, field) in [
        (json!([0]), "inputs.trackIds"),
        (json!([1, 256]), "inputs.trackIds[1]"),
    ] {
        request["inputs"]["trackIds"] = ids;
        assert_eq!(validate(&request, &[]).unwrap_err().field.unwrap(), field);
    }
}

#[test]
fn tracked_points_take_no_foreground() {
    let mut request = support::request("cotracker3-video-track");
    validate(&request, &[]).unwrap();
    for points in [
        json!([{"x": 1, "y": 1, "foreground": true}]),
        json!([]),
        json!(vec![json!({"x": 1, "y": 1}); 257]),
    ] {
        request["inputs"]["points"] = points;
        assert_eq!(
            validate(&request, &[]).unwrap_err().field.unwrap(),
            "inputs.points"
        );
    }
}
