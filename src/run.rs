use clap::{Arg, ArgAction, ArgMatches, Command, builder::PossibleValuesParser, value_parser};
use serde_json::{Map, Value, json};
use std::{
    collections::HashMap,
    ffi::{OsStr, OsString},
    path::{Path, PathBuf},
};

const GROUPS: [&str; 2] = ["inputs", "params"];

fn operation(kind: &str) -> &'static Value {
    ggen::operations::lookup(kind).unwrap()
}

fn fields(
    operation: &'static Value,
    group: &str,
) -> impl Iterator<Item = (&'static str, &'static Value)> {
    operation[group]
        .as_object()
        .into_iter()
        .flatten()
        .map(|(key, definition)| (key.as_str(), definition))
}

fn flag(key: &str) -> String {
    key.chars()
        .flat_map(|c| match c.is_ascii_uppercase() {
            true => vec!['-', c.to_ascii_lowercase()],
            false => vec![c],
        })
        .collect()
}

/// The kind given to `run`: its first positional argument, if no flag that
/// `run` does not know comes before it.
pub fn named_kind(command: &Command, args: &[String]) -> Option<&'static str> {
    if args.get(1).map(String::as_str) != Some("run") {
        return None;
    }
    let run = command.find_subcommand("run")?;
    let takes_value = |arg: &str| {
        run.get_arguments()
            .find(|known| match arg.strip_prefix("--") {
                Some(long) => known.get_long() == Some(long),
                None => arg.len() == 2 && known.get_short() == arg.chars().nth(1),
            })
            .map(|known| known.get_action().takes_values())
    };
    let mut rest = args[2..].iter();
    while let Some(arg) = rest.next() {
        if arg == "--" {
            let kind = rest.next()?;
            return ggen::operations::kinds().find(|k| k == kind);
        }
        if !arg.starts_with('-') || arg == "-" {
            return ggen::operations::kinds().find(|kind| kind == arg);
        }
        if arg.starts_with("--") && arg.contains('=') {
            continue;
        }
        match takes_value(arg) {
            Some(true) => {
                rest.next();
            }
            Some(false) => {}
            None if !arg.starts_with("--") && arg.len() > 2 => {}
            None => return None,
        }
    }
    None
}

pub fn with_kind_args(mut command: Command, kind: &str) -> Command {
    let operation = operation(kind);
    command = command.about(operation["description"].as_str().unwrap());
    for group in GROUPS {
        for (key, definition) in fields(operation, group) {
            command = command.arg(arg(group, key, definition));
        }
    }
    for (key, definition) in fields(operation, "components") {
        let mut file = Arg::new(format!("components.{key}"))
            .long(flag(key))
            .value_name("FILE")
            .help_heading("Components");
        if let Some(default) = definition["default"]["file"].as_str() {
            file = file.help(format!("[default: {default}]"));
        }
        command = command.arg(file);
        if definition["loras"] == true {
            let defaults: String = definition["default"]["loras"]
                .as_array()
                .into_iter()
                .flatten()
                .map(|lora| format!(" [default: {}]", lora["file"].as_str().unwrap()))
                .collect();
            command = command.arg(
                Arg::new(format!("loras.{key}"))
                    .long(format!("{}-lora", flag(key)))
                    .action(ArgAction::Append)
                    .value_name("FILE[:STRENGTH]")
                    .help_heading("Components")
                    .help(format!("A LoRA adapter [default strength: 1]{defaults}")),
            );
        }
    }
    command
}

fn arg(group: &str, key: &str, definition: &'static Value) -> Arg {
    let heading = if group == "inputs" {
        "Inputs"
    } else {
        "Params"
    };
    let arg = Arg::new(format!("{group}.{key}"))
        .long(flag(key))
        .help_heading(heading);
    let mut help = definition["description"]
        .as_str()
        .unwrap_or_default()
        .to_owned();
    if let Some(default) = definition.get("default").filter(|d| d != &&json!([])) {
        let default = default.as_str().map_or(default.to_string(), str::to_owned);
        help = format!("{help} [default: {default}]")
            .trim_start()
            .to_owned();
    }
    let arg = match definition["type"].as_str().unwrap() {
        "integer" => arg
            .value_parser(value_parser!(i64))
            .allow_negative_numbers(true)
            .value_name("INTEGER"),
        "number" => arg
            .value_parser(value_parser!(f64))
            .allow_negative_numbers(true)
            .value_name("NUMBER"),
        "boolean" => arg
            .value_parser(value_parser!(bool))
            .num_args(0..=1)
            .default_missing_value("true")
            .value_name("BOOL"),
        "string" => match definition["enum"].as_array() {
            Some(choices) => arg
                .value_name("TEXT")
                .value_parser(PossibleValuesParser::new(
                    choices.iter().map(|choice| choice.as_str().unwrap()),
                )),
            None => arg.value_name("TEXT"),
        },
        "guideImage[]" | "guideAudio[]" => arg.action(ArgAction::Append).value_name("FRAME:FILE"),
        "take[]" => arg.action(ArgAction::Append).value_name("FILE:TEXT"),
        "reference[]" => arg
            .action(ArgAction::Append)
            .value_name(if definition["text"] == false {
                "FILE"
            } else {
                "FILE[:TEXT]"
            }),
        "integer[]" => arg
            .action(ArgAction::Append)
            .value_delimiter(',')
            .value_parser(value_parser!(i64))
            .value_name("INTEGER,..."),
        "point[]" => {
            arg.action(ArgAction::Append)
                .value_name(if definition["foreground"] == false {
                    "X,Y"
                } else {
                    "X,Y[,FOREGROUND]"
                })
        }
        "box" => arg.value_name("X0,Y0,X1,Y1"),
        "box[]" => arg.action(ArgAction::Append).value_name("X0,Y0,X1,Y1"),
        _ => arg.action(ArgAction::Append).value_name("FILE"),
    };
    arg.help(help)
}

fn lora(flag: &str, value: &str) -> Result<Value, String> {
    let Some((file, strength)) = value.split_once(':') else {
        return Ok(json!({"file": value}));
    };
    let strength = strength
        .parse::<f64>()
        .map_err(|_| format!("--{flag}: expected FILE[:STRENGTH], got {value:?}"))?;
    Ok(json!({"file": file, "strength": strength}))
}

fn guide(flag: &str, value: &str) -> Result<Value, String> {
    value
        .split_once(':')
        .and_then(|(frame, path)| Some(json!({"frame": frame.parse::<u64>().ok()?, "path": path})))
        .ok_or_else(|| format!("--{flag}: expected FRAME:FILE, got {value:?}"))
}

fn coordinates(flag: &str, value: &str, shape: &str, count: usize) -> Result<Vec<u64>, String> {
    let numbers = value
        .split(',')
        .take(count)
        .map(|n| n.trim().parse::<u64>().ok())
        .collect::<Option<Vec<_>>>()
        .filter(|numbers| numbers.len() == count);
    numbers.ok_or_else(|| format!("--{flag}: expected {shape}, got {value:?}"))
}

fn point(flag: &str, value: &str) -> Result<Value, String> {
    let shape = "X,Y[,FOREGROUND]";
    let xy = coordinates(flag, value, shape, 2)?;
    let mut point = json!({"x": xy[0], "y": xy[1]});
    match value.splitn(3, ',').nth(2).map(str::trim) {
        None => {}
        Some("true") => point["foreground"] = json!(true),
        Some("false") => point["foreground"] = json!(false),
        Some(_) => return Err(format!("--{flag}: expected {shape}, got {value:?}")),
    }
    Ok(point)
}

fn region(flag: &str, value: &str) -> Result<Value, String> {
    let shape = "X0,Y0,X1,Y1";
    if value.split(',').count() != 4 {
        return Err(format!("--{flag}: expected {shape}, got {value:?}"));
    }
    let n = coordinates(flag, value, shape, 4)?;
    Ok(json!({"x0": n[0], "y0": n[1], "x1": n[2], "y1": n[3]}))
}

fn split_file(value: &str) -> (&str, Option<&str>) {
    let drive = value.as_bytes().get(..3).is_some_and(|prefix| {
        prefix[0].is_ascii_alphabetic() && prefix[1] == b':' && matches!(prefix[2], b'\\' | b'/')
    });
    let start = if drive { 2 } else { 0 };
    match value[start..].split_once(':') {
        Some((path, text)) => (&value[..start + path.len()], Some(text)),
        None => (value, None),
    }
}

fn take(flag: &str, value: &str) -> Result<Value, String> {
    match split_file(value) {
        (path, Some(text)) => Ok(json!({"text": text, "audio": {"path": path}})),
        _ => Err(format!("--{flag}: expected FILE:TEXT, got {value:?}")),
    }
}

fn reference(value: &str) -> Value {
    match split_file(value) {
        (path, Some(text)) => json!({"text": text, "audio": {"path": path}}),
        (path, None) => json!({"audio": {"path": path}}),
    }
}

/// The request body: `base` with `kind` set and the flags' inputs and params over its own.
pub fn request(
    kind: &str,
    matches: &ArgMatches,
    base: Option<Value>,
    formats: &[String],
    output: Option<&Path>,
) -> Result<Value, String> {
    let operation = operation(kind);
    let mut request = base.unwrap_or_else(|| json!({}));
    let body = request
        .as_object_mut()
        .ok_or("--request: expected a JSON object")?;
    body.insert("kind".into(), json!(kind));
    for group in GROUPS {
        let given = body
            .entry(group)
            .or_insert_with(|| json!({}))
            .as_object_mut()
            .ok_or_else(|| format!("--request: {group}: expected an object"))?;
        for (key, definition) in fields(operation, group) {
            let id = format!("{group}.{key}");
            let value = match definition["type"].as_str().unwrap() {
                "integer" => matches.get_one::<i64>(&id).map(|n| json!(n)),
                "number" => matches.get_one::<f64>(&id).map(|n| json!(n)),
                "boolean" => matches.get_one::<bool>(&id).map(|b| json!(b)),
                "string" => matches.get_one::<String>(&id).map(|s| json!(s)),
                "guideImage[]" | "guideAudio[]" => matches
                    .get_many::<String>(&id)
                    .map(|values| values.map(|v| guide(&flag(key), v)).collect())
                    .transpose()?
                    .map(Value::Array),
                "take[]" => matches
                    .get_many::<String>(&id)
                    .map(|values| values.map(|v| take(&flag(key), v)).collect())
                    .transpose()?
                    .map(Value::Array),
                "reference[]" if definition["text"] != false => matches
                    .get_many::<String>(&id)
                    .map(|values| values.map(|v| reference(v)).collect()),
                "integer[]" => matches
                    .get_many::<i64>(&id)
                    .map(|values| values.map(|n| json!(n)).collect()),
                "point[]" => matches
                    .get_many::<String>(&id)
                    .map(|values| values.map(|v| point(&flag(key), v)).collect())
                    .transpose()?
                    .map(Value::Array),
                "box" => matches
                    .get_one::<String>(&id)
                    .map(|v| region(&flag(key), v))
                    .transpose()?,
                "box[]" => matches
                    .get_many::<String>(&id)
                    .map(|values| values.map(|v| region(&flag(key), v)).collect())
                    .transpose()?
                    .map(Value::Array),
                "reference[]" => matches
                    .get_many::<String>(&id)
                    .map(|paths| paths.map(|path| json!({"audio": {"path": path}})).collect()),
                _ => matches
                    .get_many::<String>(&id)
                    .map(|paths| paths.map(|path| json!({"path": path})).collect()),
            };
            if let Some(value) = value {
                given.insert(key.into(), value);
            }
        }
    }
    let given = body
        .entry("components")
        .or_insert_with(|| json!({}))
        .as_object_mut()
        .ok_or("--request: components: expected an object")?;
    for (key, _) in fields(operation, "components") {
        let file = matches.get_one::<String>(&format!("components.{key}"));
        let lora_flag = format!("{}-lora", flag(key));
        let loras = matches
            .try_get_many::<String>(&format!("loras.{key}"))
            .ok()
            .flatten()
            .map(|values| {
                values
                    .map(|v| lora(&lora_flag, v))
                    .collect::<Result<Vec<_>, _>>()
            })
            .transpose()?;
        if file.is_none() && loras.is_none() {
            continue;
        }
        let component = given
            .entry(key)
            .or_insert_with(|| json!({}))
            .as_object_mut()
            .ok_or_else(|| format!("--request: components.{key}: expected an object"))?;
        if let Some(file) = file {
            component.retain(|field, _| field == "loras");
            component.insert("file".into(), json!(file));
        }
        if let Some(loras) = loras {
            component.insert("loras".into(), json!(loras));
        }
    }
    if given.is_empty() {
        body.remove("components");
    }
    set_formats(operation, body, formats, output)?;
    Ok(request)
}

fn set_formats(
    operation: &'static Value,
    body: &mut Map<String, Value>,
    formats: &[String],
    output: Option<&Path>,
) -> Result<(), String> {
    let given = body
        .entry("formats")
        .or_insert_with(|| json!({}))
        .as_object_mut()
        .ok_or("--request: formats: expected an object")?;
    for format in formats {
        let (key, value) = format
            .split_once('=')
            .ok_or_else(|| format!("--format: expected KEY=VALUE, got {format:?}"))?;
        let value = match key {
            "frame" => json!(
                value
                    .parse::<i64>()
                    .map_err(|_| format!("--format: frame: expected an integer, got {value:?}"))?
            ),
            "frames" => json!(
                value
                    .split(',')
                    .map(str::parse)
                    .collect::<Result<Vec<i64>, _>>()
                    .map_err(|_| format!(
                        "--format: frames: expected integers separated by commas, got {value:?}"
                    ))?
            ),
            _ => json!(value),
        };
        given.insert(key.into(), value);
    }
    if let Some(output) = output {
        let choices = ggen::operations::format_choices(operation);
        if given.keys().all(|key| key == "frame")
            && let Some(extension) = output.extension()
        {
            let extension = extension.to_string_lossy().to_ascii_lowercase();
            let mut keys = choices
                .iter()
                .filter(|(key, values)| *key != "images" && values.contains(&extension.as_str()));
            match (keys.next(), keys.next()) {
                (Some((key, _)), None) => {
                    given.insert((*key).into(), json!(extension));
                }
                _ => {
                    return Err(format!(
                        "-o: no output format of this kind writes .{extension}"
                    ));
                }
            }
        }
        if let Some(key) = ["images", "frames"]
            .iter()
            .find(|key| given.contains_key(**key))
        {
            return Err(format!(
                "-o: formats.{key} writes several files; use --output-dir"
            ));
        }
        if let Some(extension) = output.extension() {
            let extension = extension.to_string_lossy().to_ascii_lowercase();
            if let Some((key, value)) = given.iter().find(|(key, _)| *key != "frame")
                && value.as_str() != Some(extension.as_str())
            {
                return Err(format!("-o: formats.{key} is {value}, not .{extension}"));
            }
        }
    }
    if given.is_empty() {
        body.remove("formats");
    }
    Ok(())
}

fn files(outputs: &mut Value) -> Vec<&mut Value> {
    let mut files = Vec::new();
    for output in outputs.as_array_mut().into_iter().flatten() {
        if output["type"] == "images" {
            for item in output["items"].as_array_mut().into_iter().flatten() {
                files.push(&mut item["file"]);
            }
        } else {
            files.push(&mut output["file"]);
        }
    }
    files
}

fn candidates(dir: &Path, name: &OsStr) -> impl Iterator<Item = PathBuf> {
    let path = Path::new(name);
    let (stem, extension) = (path.file_stem().unwrap_or(name), path.extension());
    let numbered = (1..).map(move |n| {
        let mut name = stem.to_owned();
        name.push(format!("-{n}"));
        if let Some(extension) = extension {
            name.push(".");
            name.push(extension);
        }
        name
    });
    std::iter::once(name.to_owned())
        .chain(numbered)
        .map(move |name| dir.join(name))
}

/// Creates the first of `name`, `name-1`, `name-2` and so on that nothing in
/// `dir` holds, as an empty file or a directory.
fn claim(dir: &Path, name: &OsStr, directory: bool) -> Result<PathBuf, String> {
    for candidate in candidates(dir, name) {
        let claimed = match directory {
            true => std::fs::create_dir(&candidate),
            false => std::fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&candidate)
                .map(drop),
        };
        match claimed {
            Ok(()) => return Ok(candidate),
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {}
            Err(e) => return Err(format!("{}: {e}", candidate.display())),
        }
    }
    unreachable!()
}

/// Moves the files of a succeeded job's `outputs` from `staging` to `output` or under
/// `dir`, and points `outputs` at them. With `keep_existing`, an output whose name is
/// taken in `dir` gets the name with `-1`, `-2` and so on added.
pub fn place(
    outputs: &mut Value,
    staging: &Path,
    output: Option<&Path>,
    dir: &Path,
    keep_existing: bool,
) -> Result<(), String> {
    let mut files = files(outputs);
    if let Some(output) = output {
        let [file] = files.as_mut_slice() else {
            let count = files.len();
            return Err(format!("-o: the job wrote {count} files; use --output-dir"));
        };
        let target = std::path::absolute(output).map_err(|e| e.to_string())?;
        std::fs::rename(file.as_str().unwrap_or_default(), &target)
            .map_err(|e| format!("{}: {e}", target.display()))?;
        **file = json!(target);
        return Ok(());
    }
    let mut claimed: HashMap<OsString, PathBuf> = HashMap::new();
    for file in files {
        let source = PathBuf::from(file.as_str().unwrap_or_default());
        let unexpected = || format!("unexpected output path {}", source.display());
        let mut parts = source
            .strip_prefix(staging)
            .map_err(|_| unexpected())?
            .iter()
            .skip(1);
        let top = parts.next().ok_or_else(unexpected)?;
        let rest: PathBuf = parts.collect();
        let target = match (keep_existing, rest.as_os_str().is_empty()) {
            (false, true) => dir.join(top),
            (false, false) => dir.join(top).join(&rest),
            (true, true) => claim(dir, top, false)?,
            (true, false) => match claimed.get(top) {
                Some(base) => base.join(&rest),
                None => {
                    let base = claim(dir, top, true)?;
                    claimed.insert(top.to_owned(), base.clone());
                    base.join(&rest)
                }
            },
        };
        if let Some(parent) = target.parent() {
            std::fs::create_dir_all(parent).map_err(|e| format!("{}: {e}", parent.display()))?;
        }
        std::fs::rename(&source, &target).map_err(|e| format!("{}: {e}", target.display()))?;
        *file = json!(target);
    }
    Ok(())
}

#[test]
fn every_kind_takes_its_inputs_and_params_as_flags() {
    for kind in ggen::operations::kinds() {
        let command = crate::cli_command().mut_subcommand("run", |c| with_kind_args(c, kind));
        command.debug_assert();
    }
    let command = crate::cli_command();
    let named = |args: &str| {
        let args: Vec<String> = args.split(' ').map(Into::into).collect();
        named_kind(&command, &args)
    };
    assert_eq!(
        named(
            "ggen run --url u -o x.wav stable_audio/audio.generate --prompt krea2/image.generate"
        ),
        Some("stable_audio/audio.generate")
    );
    assert_eq!(
        named("ggen run --offline --output-dir=d krea2/image.generate"),
        Some("krea2/image.generate")
    );
    assert_eq!(named("ggen run --prompt krea2/image.generate"), None);
    let kind = "stable_audio/audio.generate";
    let matches = crate::cli_command()
        .mut_subcommand("run", |c| with_kind_args(c, kind))
        .try_get_matches_from(["ggen", "run", kind, "--cfg-scale", "-1"])
        .unwrap();
    let matches = matches.subcommand_matches("run").unwrap();
    let request = request(kind, matches, None, &[], None).unwrap();
    assert_eq!(request["params"]["cfgScale"], -1.0);
    assert_eq!(flag("negativePrompt"), "negative-prompt");
}

#[test]
fn takes_and_references_split_the_file_from_the_text() {
    let kind = "fish_drama3/audio.speech";
    let matches = crate::cli_command()
        .mut_subcommand("run", |c| with_kind_args(c, kind))
        .try_get_matches_from([
            "ggen",
            "run",
            kind,
            "--prompt",
            "b",
            "--previous-takes",
            "a.wav:[calm] Note: a",
            "--previous-takes",
            r"C:\takes\b.wav:b",
            "--references",
            "a.wav",
            "--references",
            "b.wav:<b>",
        ])
        .unwrap();
    let matches = matches.subcommand_matches("run").unwrap();
    let request = request(kind, matches, None, &[], None).unwrap();
    assert_eq!(
        request["inputs"]["previousTakes"],
        json!([
            {"text": "[calm] Note: a", "audio": {"path": "a.wav"}},
            {"text": "b", "audio": {"path": r"C:\takes\b.wav"}},
        ])
    );
    assert_eq!(
        request["inputs"]["references"],
        json!([{"audio": {"path": "a.wav"}}, {"text": "<b>", "audio": {"path": "b.wav"}}])
    );
    assert!(take("previous-takes", "a.wav").is_err());
}

#[test]
fn boxes_repeat_their_flag() {
    let kind = "rtmw/image.pose";
    let request = |boxes: [&str; 2]| {
        let matches = crate::cli_command()
            .mut_subcommand("run", |c| with_kind_args(c, kind))
            .try_get_matches_from([
                "ggen", "run", kind, "--images", "a.png", "--boxes", boxes[0], "--boxes", boxes[1],
            ])
            .unwrap();
        request(
            kind,
            matches.subcommand_matches("run").unwrap(),
            None,
            &[],
            None,
        )
    };
    assert_eq!(
        request(["0,1,2,3", "4,5,6,7"]).unwrap()["params"]["boxes"],
        json!([
            {"x0": 0, "y0": 1, "x1": 2, "y1": 3},
            {"x0": 4, "y0": 5, "x1": 6, "y1": 7},
        ])
    );
    assert!(request(["0,1,2,3", "4,5,6"]).is_err());
}

#[test]
fn a_voice_without_text_keeps_the_colons_of_its_path() {
    let kind = "zonos2/audio.speech";
    let matches = crate::cli_command()
        .mut_subcommand("run", |c| with_kind_args(c, kind))
        .try_get_matches_from([
            "ggen",
            "run",
            kind,
            "--prompt",
            "a",
            "--references",
            "voice:01.wav",
        ])
        .unwrap();
    let matches = matches.subcommand_matches("run").unwrap();
    let request = request(kind, matches, None, &[], None).unwrap();
    assert_eq!(
        request["inputs"]["references"],
        json!([{"audio": {"path": "voice:01.wav"}}])
    );
}

#[test]
fn placed_files_keep_their_names_under_the_output_directory() {
    let root = tempfile::tempdir().unwrap();
    let staging = root.path().join("staging");
    let dir = root.path().join("out");
    std::fs::create_dir_all(staging.join("job/frames")).unwrap();
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(staging.join("job/video.webm"), b"v").unwrap();
    std::fs::write(staging.join("job/frames/0.png"), b"f").unwrap();
    let mut outputs = json!([
        {"type": "video", "file": staging.join("job/video.webm")},
        {"type": "images", "items": [{"file": staging.join("job/frames/0.png")}]},
    ]);
    place(&mut outputs, &staging, None, &dir, false).unwrap();
    assert_eq!(outputs[0]["file"], json!(dir.join("video.webm")));
    assert_eq!(
        outputs[1]["items"][0]["file"],
        json!(dir.join("frames").join("0.png"))
    );
    assert_eq!(std::fs::read(dir.join("video.webm")).unwrap(), b"v");
    assert_eq!(std::fs::read(dir.join("frames/0.png")).unwrap(), b"f");
}
