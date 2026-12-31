use super::*;
use serde_json::json;

#[test]
fn scales_from_original_frames() {
    assert_eq!(seedvr2_output_size(1280, 720, 1080), Some((1920, 1080)));
    assert_eq!(seedvr2_output_size(720, 1280, 1440), Some((1440, 2560)));
    assert_eq!(seedvr2_output_size(1920, 1080, 720), Some((1280, 720)));
    assert_eq!(seedvr2_output_size(20_000_000, 1, 8192), None);
    assert_eq!(seedvr2_output_size(0, 0, 1080), None);
}

#[test]
fn kandinsky_imagesr_canvas_pads_to_one_tile() {
    assert_eq!(
        kandinsky_imagesr_canvas_bytes(100, 100, 2),
        1024 * 1024 * 12
    );
    assert_eq!(
        kandinsky_imagesr_canvas_bytes(100, 100, 4),
        1024 * 1024 * 12
    );
    assert_eq!(
        kandinsky_imagesr_canvas_bytes(4096, 2048, 2),
        8192 * 4096 * 12
    );
    assert!(kandinsky_imagesr_canvas_bytes(4729, 4729, 2) <= KANDINSKY_IMAGESR_TENSOR_LIMIT);
    assert!(kandinsky_imagesr_canvas_bytes(4730, 4730, 2) > KANDINSKY_IMAGESR_TENSOR_LIMIT);
}

#[test]
fn relay_vsr_output_is_bounded_at_the_scale() {
    assert_eq!(
        relay_vsr_output_bytes(320, 192, 2, 3, 16),
        (737_280 * 3, 737_280 * 3)
    );
    assert_eq!(
        relay_vsr_output_bytes(320, 192, 4, 3, 16),
        (737_280 * 4 * 3, 737_280 * 4 * 3)
    );
    let (window, video) = relay_vsr_output_bytes(3840, 2160, 2, 100, 16);
    assert!(window > RELAY_VSR_WINDOW_LIMIT && video > RELAY_VSR_VIDEO_LIMIT);
    let (window, video) = relay_vsr_output_bytes(1920, 1080, 2, 100, 16);
    assert!(window <= RELAY_VSR_WINDOW_LIMIT && video <= RELAY_VSR_VIDEO_LIMIT);
    let (window, video) = relay_vsr_output_bytes(1920, 1080, 4, 100, 16);
    assert!(window > RELAY_VSR_WINDOW_LIMIT && video > RELAY_VSR_VIDEO_LIMIT);
}

#[test]
fn webm_output_limit_uses_the_relay_vsr_scale() {
    let request = |scale: u64| json!({"inputs": {"videos": [{"frames": [1]}], "scale": scale, "windowSize": 2}, "formats": {"video": "webm"}});
    let size = Some((4096, 64));
    assert!(check_output_size("relay_vsr", &request(2), None, size).is_ok());
    let error = check_output_size("relay_vsr", &request(4), None, size).unwrap_err();
    assert_eq!(error.field.as_deref(), Some("inputs.scale"));
}

#[test]
fn depth_anything3_needs_at_least_one_patch_on_the_short_side() {
    let request = json!({"inputs": {"inputSize": 14}});
    for (w, h) in [(300, 100), (13, 28), (28, 13)] {
        let image = [("inputs.images[0]".to_owned(), (w, h))];
        let error = check_images("depth_anything3", &request, &image).unwrap_err();
        assert_eq!(error.field.as_deref(), Some("inputs.inputSize"));
    }
    let image = [("inputs.images[0]".to_owned(), (28, 14))];
    assert!(check_images("depth_anything3", &request, &image).is_ok());
}

#[test]
fn anyline_output_is_at_most_16384_on_the_longer_edge() {
    let check = |size: u32, width, height| {
        let request = json!({"inputs": {"inputSize": size}});
        let image = [("inputs.images[0]".to_owned(), (width, height))];
        check_images("anyline", &request, &image)
    };
    assert!(check(1280, 100, 1280).is_ok());
    assert!(check(640, 1281, 100).is_ok());
    let error = check(1280, 1281, 100).unwrap_err();
    assert_eq!(error.field.as_deref(), Some("inputs.inputSize"));
}

#[test]
fn imaging_inputs_must_fit_the_image() {
    let sizes = |mask: (u32, u32)| {
        vec![
            ("inputs.images[0]".to_owned(), (320, 192)),
            ("inputs.masks[0]".to_owned(), mask),
        ]
    };
    let request = json!({"inputs": {}});
    assert!(check_images("lama", &request, &sizes((320, 192))).is_ok());
    let error = check_images("lama", &request, &sizes((192, 320))).unwrap_err();
    assert_eq!(error.field.as_deref(), Some("inputs.masks[0]"));
    let large = [("inputs.images[0]".to_owned(), (16385, 1))];
    assert!(check_images("krea2", &request, &large).is_ok());
    let error = check_images("siglip2", &request, &large).unwrap_err();
    assert_eq!(error.field.as_deref(), Some("inputs.images[0]"));
    let image = [("inputs.images[0]".to_owned(), (320, 192))];
    for (inputs, field) in [
        (json!({"points": [{"x": 319, "y": 191}]}), None),
        (
            json!({"points": [{"x": 0, "y": 0}, {"x": 320, "y": 0}]}),
            Some("inputs.points[1]"),
        ),
        (
            json!({"box": {"x0": 0, "y0": 0, "x1": 320, "y1": 192}}),
            None,
        ),
        (
            json!({"box": {"x0": 0, "y0": 0, "x1": 320, "y1": 193}}),
            Some("inputs.box"),
        ),
        (
            json!({"boxes": [
                {"x0": 0, "y0": 0, "x1": 320, "y1": 192},
                {"x0": 0, "y0": 0, "x1": 321, "y1": 192},
            ]}),
            Some("inputs.boxes[1]"),
        ),
    ] {
        let result = check_images("sam", &json!({"inputs": inputs}), &image);
        assert_eq!(result.err().and_then(|e| e.field), field.map(str::to_owned));
    }
}

#[test]
fn nafnet_input_has_fewer_than_33554432_padded_pixels() {
    let check = |width, height| {
        let sizes = [("inputs.images[0]".to_owned(), (width, height))];
        check_images("nafnet", &json!({}), &sizes)
    };
    assert!(check(4096, 8176).is_ok());
    let error = check(4096, 8177).unwrap_err();
    assert_eq!(error.field.as_deref(), Some("inputs.images[0]"));
}

#[test]
fn yunet_input_fits_the_tensors_of_the_engine() {
    let check = |width, height| {
        let sizes = [("inputs.images[0]".to_owned(), (width, height))];
        check_images("yunet", &json!({}), &sizes)
    };
    assert!(check(16384, 32736).is_err());
    assert!(check(16384, 16384).is_ok());
    let error = check(16384, 16384 + 1).unwrap_err();
    assert_eq!(error.field.as_deref(), Some("inputs.images[0]"));
}

#[test]
fn rife_input_is_at_most_120_fps_and_16777216_padded_pixels() {
    let check = |fps: f64, video, size| {
        let request = json!({"operation": "video.interpolate",
            "inputs": {"videos": [{"fps": fps, "frames": [1]}]}, "formats": {"video": video}});
        check_output_size("rife", &request, None, Some(size))
            .err()
            .and_then(|e| e.field)
    };
    let field = Some("inputs.videos[0]".to_owned());
    assert_eq!(check(120., "webm", (4096, 4096)), None);
    assert_eq!(check(120.5, "webm", (64, 64)), field);
    assert_eq!(check(24., "webm", (4097, 4096)), field);
    assert_eq!(check(24., "none", (16384, 1024)), None);
    assert_eq!(check(24., "webm", (16384, 1024)), field);
}

#[test]
fn rife_cuts_are_less_than_the_frame_count() {
    let check = |cuts: Value| {
        let request =
            json!({"inputs": {"videos": [{"fps": 24, "frames": [1, 2, 3]}], "cuts": cuts}});
        check_output_size("rife", &request, None, Some((64, 64)))
            .err()
            .and_then(|e| e.field)
    };
    assert_eq!(check(json!([1, 2])), None);
    assert_eq!(check(json!([1, 3])).as_deref(), Some("inputs.cuts[1]"));
}

#[test]
fn a_video_only_read_is_at_most_16384_per_edge() {
    let request = json!({});
    for family in [
        "transnet2",
        "rf_detr",
        "sam2_1",
        "sam3_1",
        "videoprism",
        "git",
        "videomae",
    ] {
        assert!(check_output_size(family, &request, None, Some((16384, 1))).is_ok());
        let error = check_output_size(family, &request, None, Some((1, 16385))).unwrap_err();
        assert_eq!(error.field.as_deref(), Some("inputs.videos[0]"));
    }
}

#[test]
fn a_tracked_subject_lies_inside_the_video() {
    let field = |inputs: Value, size| {
        let request = json!({"inputs": inputs, "formats": {"video": "webm"}});
        check_output_size("sam2_1", &request, None, Some(size))
            .err()
            .and_then(|e| e.field)
    };
    let point = |x| json!({"points": [{"x": x, "y": 0}]});
    assert_eq!(field(point(63), (64, 32)), None);
    assert_eq!(
        field(point(64), (64, 32)).as_deref(),
        Some("inputs.points[0]")
    );
    let region = |y1| json!({"box": {"x0": 0, "y0": 0, "x1": 64, "y1": y1}});
    assert_eq!(field(region(32), (64, 32)), None);
    assert_eq!(field(region(33), (64, 32)).as_deref(), Some("inputs.box"));
    assert_eq!(
        field(point(0), (16384, 1)).as_deref(),
        Some("inputs.videos[0]")
    );
}

#[test]
fn sam3_1_holds_the_masks_in_8_gib() {
    let field = |frames: usize| {
        let request = json!({"inputs": {"videos": [{"fps": 24, "frames": vec![0; frames]}]}});
        check_output_size("sam3_1", &request, None, Some((1920, 1080)))
            .err()
            .and_then(|e| e.field)
    };
    assert_eq!(field(1035), None);
    assert_eq!(field(1036).as_deref(), Some("inputs.videos[0].frames"));
}

#[test]
fn fgt_frames_fit_the_attention_window_and_8_gib() {
    let field = |frames: usize, size| {
        let request = json!({"inputs": {"videos": [{"frames": vec![0; frames]}]}});
        check_output_size("fgt", &request, None, Some(size))
            .err()
            .and_then(|e| e.field)
    };
    let frames = Some("inputs.videos[0].frames".to_owned());
    for (size, limit) in [
        ((960, 540), 520),
        ((720, 1280), 520),
        ((1080, 1080), 560),
        ((720, 480), 530),
        ((1920, 1080), 517),
    ] {
        assert_eq!(field(limit, size), None);
        assert_eq!(field(limit + 1, size), frames);
    }
    assert_eq!(field(1, (1, 1)), None);
    assert_eq!(field(1, (16385, 9)).as_deref(), Some("inputs.videos[0]"));
}

#[test]
fn masks_cover_every_frame_of_the_video() {
    let check = |masks: Value, ids: Value, mask_size| {
        let request =
            json!({"inputs": {"videos": [{"frames": [1, 2]}], "masks": [masks], "trackIds": ids}});
        check_video_masks(&request, Some((64, 32)), mask_size)
            .err()
            .and_then(|e| e.field)
    };
    let png = json!({"frames": [1, 2]});
    let webm = json!({"frames": [1, 2], "lossy": true});
    let (none, two) = (json!([]), json!([2]));
    let size = Some((64, 32));
    assert_eq!(check(png.clone(), two.clone(), size), None);
    assert_eq!(check(webm.clone(), none.clone(), size), None);
    assert_eq!(check(webm, two, size).as_deref(), Some("inputs.trackIds"));
    assert_eq!(
        check(png, none.clone(), Some((32, 64))).as_deref(),
        Some("inputs.masks[0]")
    );
    assert_eq!(
        check(json!({"frames": [1]}), none, size).as_deref(),
        Some("inputs.masks[0].frames")
    );
}

#[test]
fn video_depth_anything_holds_the_video_in_8_gib() {
    let field = |frames: usize, input_size, size| {
        let request = json!({
            "inputs": {"videos": [{"fps": 24, "frames": vec![0; frames]}], "inputSize": input_size},
        });
        check_output_size("video_depth_anything", &request, None, Some(size))
            .err()
            .and_then(|e| e.field)
    };
    assert_eq!(field(591, 518, (1920, 1080)), None);
    assert_eq!(
        field(592, 518, (1920, 1080)).as_deref(),
        Some("inputs.videos[0].frames")
    );
    assert_eq!(field(1, 14, (178, 100)), None);
    assert_eq!(
        field(1, 14, (400, 100)).as_deref(),
        Some("inputs.inputSize")
    );
    assert_eq!(field(1, 28, (400, 100)), None);
    assert_eq!(
        field(1, 518, (16385, 9000)).as_deref(),
        Some("inputs.videos[0]")
    );
}

#[test]
fn cuts_lie_inside_the_video() {
    let check = |cut: u64| {
        let request = json!({
            "inputs": {"videos": [{"fps": 24, "frames": ["0.png", "1.png"]}], "cuts": [1, cut]},
        });
        check_output_size("rf_detr", &request, None, Some((64, 64)))
    };
    assert!(check(1).is_ok());
    assert_eq!(
        check(2).unwrap_err().field.as_deref(),
        Some("inputs.cuts[1]")
    );
}

#[test]
fn interpolation_doubles_the_frame_rate_and_count() {
    let request = |operation: &str, fps: Value, frame: i64| {
        json!({"operation": operation, "formats": {"frame": frame},
            "inputs": {"videos": [{"fps": fps, "frames": [1, 2]}]}})
    };
    for (fps, doubled) in [(24.into(), 48.into()), (29.97.into(), 59.94.into())] {
        let fps: Value = fps;
        assert_eq!(
            output_fps(&request("video.interpolate", fps.clone(), 0)),
            Some(doubled)
        );
        assert_eq!(
            output_fps(&request("video.upscale", fps.clone(), 0)),
            Some(fps)
        );
    }
    let resolved = |operation: &str, frame: i64| {
        let mut request = request(operation, 24.into(), frame);
        resolve_frames(&mut request).ok()?;
        request["formats"]["frame"].as_i64()
    };
    assert_eq!(resolved("video.interpolate", 3), Some(3));
    assert_eq!(resolved("video.interpolate", 4), None);
    assert_eq!(resolved("video.interpolate", -1), Some(3));
    assert_eq!(resolved("video.interpolate", -5), None);
    assert_eq!(resolved("video.upscale", 2), None);
}

#[test]
fn real_cugan_input_is_at_most_4096_per_edge() {
    let request = json!({"formats": {"image": "png"}});
    assert!(check_output_size("real_cugan", &request, Some((4096, 1)), None).is_ok());
    let error = check_output_size("real_cugan", &request, Some((1, 4097)), None).unwrap_err();
    assert_eq!(error.field.as_deref(), Some("inputs.images[0]"));
}

#[test]
fn realesrgan_output_is_at_most_16384_per_edge() {
    let request = json!({"formats": {"image": "png"}});
    assert!(check_output_size("realesrgan", &request, Some((4096, 1)), None).is_ok());
    let error = check_output_size("realesrgan", &request, Some((1, 4097)), None).unwrap_err();
    assert_eq!(error.field.as_deref(), Some("inputs.images[0]"));
}

#[test]
fn cotracker3_takes_fewer_frames_with_more_points() {
    let field = |frames: usize, points: usize, size| {
        let request = json!({
            "inputs": {
                "videos": [{"fps": 24, "frames": vec![0; frames]}],
                "points": vec![json!({"x": 1, "y": 1}); points],
            },
        });
        check_output_size("cotracker3", &request, None, Some(size))
            .err()
            .and_then(|e| e.field)
    };
    let frames = Some("inputs.videos[0].frames");
    assert_eq!(field(1028, 1, (64, 64)), None);
    assert_eq!(field(1029, 1, (64, 64)).as_deref(), frames);
    assert_eq!(field(868, 256, (64, 64)), None);
    assert_eq!(field(869, 256, (64, 64)).as_deref(), frames);
    assert_eq!(field(400, 1, (4096, 4096)).as_deref(), frames);
    assert_eq!(field(2, 1, (64, 1)).as_deref(), Some("inputs.videos[0]"));
    assert_eq!(
        field(2, 1, (16385, 64)).as_deref(),
        Some("inputs.videos[0]")
    );
}

#[test]
fn depth_anything3_holds_the_video_in_8_gib() {
    let field = |frames: usize, input_size, size| {
        let request = json!({
            "inputs": {"videos": [{"fps": 24, "frames": vec![0; frames]}], "inputSize": input_size, "window": 4},
        });
        check_output_size("depth_anything3", &request, None, Some(size))
            .err()
            .and_then(|e| e.field)
    };
    assert_eq!(field(218, 504, (1920, 1080)), None);
    assert_eq!(
        field(219, 504, (1920, 1080)).as_deref(),
        Some("inputs.videos[0].frames")
    );
    assert_eq!(field(1, 14, (200, 100)), None);
    assert_eq!(
        field(1, 14, (400, 100)).as_deref(),
        Some("inputs.inputSize")
    );
    assert_eq!(
        field(1, 504, (16385, 9000)).as_deref(),
        Some("inputs.videos[0]")
    );
}

#[test]
fn every_family_with_rules_is_registered_and_listed_once() {
    for (i, (family, _)) in FAMILIES.iter().enumerate() {
        let mut operations = crate::operations::operations().iter();
        assert!(operations.any(|o| o.family == *family), "{family}");
        let later = &FAMILIES[i + 1..];
        assert!(later.iter().all(|(name, _)| name != family), "{family}");
    }
}
