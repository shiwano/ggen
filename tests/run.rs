use serde_json::{Value, json};
use std::{
    io::Write,
    path::Path,
    process::{Command, Output, Stdio},
};

fn run(dir: &Path, models: &Path, args: &[&str], stdin: &str) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_ggen"))
        .current_dir(dir)
        .args(["run", "--engine", "fake", "--model-dir"])
        .arg(models)
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(stdin.as_bytes())
        .unwrap();
    child.wait_with_output().unwrap()
}

fn succeeded(output: Output) -> Value {
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(output.status.success(), "{stderr}");
    serde_json::from_slice(&output.stdout).unwrap()
}

fn failed(output: Output) -> String {
    assert!(!output.status.success());
    assert!(output.stdout.is_empty());
    String::from_utf8(output.stderr).unwrap()
}

fn files(dir: &Path) -> Vec<String> {
    let mut names: Vec<_> = std::fs::read_dir(dir)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    names
}

const IMAGE: [&str; 7] = [
    "krea2/image.generate",
    "--prompt",
    "a teapot",
    "--width",
    "512",
    "--height",
    "256",
];

#[test]
fn run_writes_the_one_output_to_the_named_file() {
    let (dir, models) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    let args = [
        &IMAGE[..],
        &["--seed", "3", "--cfg-scale", "2", "-o", "out/teapot.png"],
    ]
    .concat();
    let done = succeeded(run(dir.path(), models.path(), &args, ""));
    let file = dir.path().join("out/teapot.png");
    assert_eq!(
        done["outputs"][0]["file"],
        json!(std::path::absolute(&file).unwrap())
    );
    assert_eq!(done["request"]["inputs"]["seed"], 3);
    assert_eq!(done["request"]["inputs"]["cfgScale"], 2.0);
    assert!(std::fs::read(&file).unwrap().starts_with(b"\x89PNG"));
    assert_eq!(files(&dir.path().join("out")), ["teapot.png"]);

    let args = [
        "stable_audio/audio.generate",
        "--prompt",
        "rain",
        "--steps",
        "2",
        "-o",
        "rain.ogg",
    ];
    let done = succeeded(run(dir.path(), models.path(), &args, ""));
    assert_eq!(done["outputs"][0]["mediaType"], "audio/ogg");
}

#[test]
fn run_writes_several_outputs_under_the_output_directory() {
    let (dir, models) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    succeeded(run(
        dir.path(),
        models.path(),
        &[&IMAGE[..], &["-o", "first.png"]].concat(),
        "",
    ));
    let args = [
        "ltx2/video.generate",
        "--prompt",
        "steam",
        "--width",
        "64",
        "--height",
        "64",
        "--images",
        "first.png",
        "--length",
        "9",
        "--steps",
        "8",
        "--format",
        "images=png",
        "--output-dir",
        "frames",
    ];
    let done = succeeded(run(dir.path(), models.path(), &args, ""));
    let frames = &done["outputs"][0];
    assert_eq!(
        (&frames["name"], &frames["count"]),
        (&json!("frames"), &json!(9))
    );
    assert_eq!(files(&dir.path().join("frames")), ["frames"]);
    assert_eq!(files(&dir.path().join("frames/frames")).len(), 9);
    assert_eq!(files(dir.path()), ["first.png", "frames"]);

    let mut frame = args[..args.len() - 4].to_vec();
    frame.extend(["--format", "frame=3", "-o", "frame.png"]);
    let done = succeeded(run(dir.path(), models.path(), &frame, ""));
    assert_eq!(
        done["request"]["formats"],
        json!({"image": "png", "frame": 3})
    );

    let mut beside = args[..args.len() - 4].to_vec();
    beside.extend(["--format", "frames=0,-1", "--output-dir", "beside"]);
    succeeded(run(dir.path(), models.path(), &beside, ""));
    assert_eq!(files(&dir.path().join("beside")), ["frames", "video.webm"]);
    assert_eq!(files(&dir.path().join("beside/frames")).len(), 2);

    let mut defaulted = args[..args.len() - 2].to_vec();
    defaulted[8] = "frame.png";
    let done = succeeded(run(dir.path(), models.path(), &defaulted, ""));
    let file = std::path::absolute(dir.path().join("frames-1/0.png")).unwrap();
    assert_eq!(done["outputs"][0]["items"][0]["file"], json!(file));
    assert_eq!(files(&dir.path().join("frames-1")).len(), 9);
}

#[test]
fn run_takes_a_request_whose_inputs_and_params_the_flags_override() {
    let (dir, models) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    let request =
        r#"{"inputs": {"prompt": "x", "width": 512, "height": 256, "seed": 5, "steps": 3}}"#;
    let args = ["krea2/image.generate", "--request", "-", "--steps", "4"];
    let done = succeeded(run(dir.path(), models.path(), &args, request));
    assert_eq!(done["request"]["inputs"]["seed"], 5);
    assert_eq!(done["request"]["inputs"]["steps"], 4);
    assert_eq!(files(dir.path()), ["image.png"]);
    let done = succeeded(run(dir.path(), models.path(), &args, request));
    let file = std::path::absolute(dir.path().join("image-1.png")).unwrap();
    assert_eq!(done["outputs"][0]["file"], json!(file));
    assert_eq!(files(dir.path()), ["image-1.png", "image.png"]);
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink("missing", dir.path().join("image-2.png")).unwrap();
        let done = succeeded(run(dir.path(), models.path(), &args, request));
        let file = std::path::absolute(dir.path().join("image-3.png")).unwrap();
        assert_eq!(done["outputs"][0]["file"], json!(file));
    }
}

#[test]
fn run_rejects_what_it_cannot_write_and_reports_the_job_error() {
    let (dir, models) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    let stderr = failed(run(
        dir.path(),
        models.path(),
        &[&IMAGE[..], &["-o", "x.jpg"]].concat(),
        "",
    ));
    assert!(stderr.contains(".jpg"), "{stderr}");
    let args = [
        "stable_audio/audio.generate",
        "--prompt",
        "rain",
        "--format",
        "audio=wav",
        "-o",
        "rain.ogg",
    ];
    let stderr = failed(run(dir.path(), models.path(), &args, ""));
    assert!(stderr.contains("formats.audio"), "{stderr}");
    let stderr = failed(run(dir.path(), models.path(), &IMAGE[..5], ""));
    let error: Value = serde_json::from_str(stderr.lines().last().unwrap()).unwrap();
    assert_eq!(error["error"]["field"], "inputs.height", "{stderr}");
    assert!(files(dir.path()).is_empty());
}

#[test]
fn run_takes_a_list_of_integers_as_repeated_or_comma_separated_flags() {
    let (dir, models) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    let frame = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/conformance/media/teapot.png"
    );
    let frames = vec![json!({"path": frame}); 5];
    let request = json!({"inputs": {"videos": [{"fps": 24, "frames": frames}]}}).to_string();
    let args = [
        "rife/video.interpolate",
        "--request",
        "-",
        "--cuts",
        "1,2",
        "--cuts",
        "4",
    ];
    let done = succeeded(run(dir.path(), models.path(), &args, &request));
    assert_eq!(done["request"]["inputs"]["cuts"], json!([1, 2, 4]));
}

#[test]
fn run_takes_component_files_and_loras_as_flags() {
    let (dir, models) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    for file in ["my/vae.safetensors", "loras/w.safetensors"] {
        let path = models.path().join(file);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, b"x").unwrap();
    }
    let request =
        r#"{"components": {"vae": {"file": "other.safetensors", "url": "https://example.com/v"}}}"#;
    let args = [
        &IMAGE[..],
        &[
            "--request",
            "-",
            "--vae",
            "my/vae.safetensors",
            "--diffusion-model-lora",
            "loras/w.safetensors:0.5",
            "--diffusion-model-lora",
            "loras/w.safetensors",
        ],
    ]
    .concat();
    let done = succeeded(run(dir.path(), models.path(), &args, request));
    let components = &done["request"]["components"];
    assert_eq!(components["vae"], json!({"file": "my/vae.safetensors"}));
    assert_eq!(
        components["diffusionModel"]["loras"],
        json!([
            {"file": "loras/w.safetensors", "strength": 0.5},
            {"file": "loras/w.safetensors", "strength": 1.0},
        ])
    );
}

#[cfg(target_os = "linux")]
#[test]
fn an_unwritable_stdout_fails_the_command_and_a_closed_one_does_not() {
    let (dir, models) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    let run = |args: &[&str], stdout: Stdio| {
        Command::new(env!("CARGO_BIN_EXE_ggen"))
            .current_dir(dir.path())
            .args(args)
            .stdin(Stdio::null())
            .stdout(stdout)
            .stderr(Stdio::piped())
            .output()
            .unwrap()
    };
    let models = models.path().to_str().unwrap();
    let engine = ["--engine", "fake", "--model-dir", models];
    let job = [&["run"], &engine[..], &IMAGE, &["-o", "teapot.png"]].concat();
    let serve = [&["serve", "--port", "0"], &engine[..]].concat();
    let full = || Stdio::from(std::fs::File::create("/dev/full").unwrap());
    for args in [&job[..], &serve, &["devices"], &["licenses"]] {
        let output = run(args, full());
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert_eq!(output.status.code(), Some(1), "{args:?}: {stderr}");
        assert!(stderr.contains("No space left"), "{args:?}: {stderr}");
        assert!(!stderr.contains("panicked"), "{args:?}: {stderr}");
    }
    assert!(dir.path().join("teapot.png").exists());
    for args in [&job[..], &["devices"], &["licenses"]] {
        let (reader, writer) = std::io::pipe().unwrap();
        drop(reader);
        let output = run(args, writer.into());
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(output.status.success(), "{args:?}: {stderr}");
    }
}
