use clap::{Arg, ArgAction, ArgMatches, Command, builder::PossibleValuesParser, value_parser};
use ggen::operations::{Input, InputType, Item, Operation};
use serde_json::{Map, Value, json};
use std::path::Path;

fn operation(kind: &str) -> &'static Operation {
    ggen::operations::lookup(kind).unwrap()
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
    command = command.about(&operation.description);
    for (key, definition) in &operation.inputs {
        command = command.arg(arg(key, definition));
    }
    for (key, definition) in &operation.components {
        let mut file = Arg::new(format!("components.{key}"))
            .long(flag(key))
            .value_name("FILE")
            .help_heading("Components");
        if let Some(default) = &definition.default {
            file = file.help(format!("[default: {}]", default.file));
        }
        command = command.arg(file);
        if definition.loras {
            let defaults: String = definition
                .default
                .iter()
                .flat_map(|default| &default.loras)
                .map(|lora| format!(" [default: {}]", lora.file))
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

fn arg(key: &str, definition: &'static Input) -> Arg {
    let arg = Arg::new(format!("inputs.{key}"))
        .long(flag(key))
        .help_heading("Inputs");
    let mut help = definition.description.clone().unwrap_or_default();
    if let Some(default) = definition.default.as_ref().filter(|d| **d != json!([])) {
        let default = default.as_str().map_or(default.to_string(), str::to_owned);
        help = format!("{help} [default: {default}]")
            .trim_start()
            .to_owned();
    }
    Form::of(&definition.kind).configure(arg).help(help)
}

/// Parses the value of the named flag.
type Parse = fn(&str, &str) -> Result<Value, String>;

/// How a flag gives an input.
enum Form {
    Integer,
    Number,
    Boolean,
    Text(Option<&'static [String]>),
    Parsed(&'static str, Parse),
    /// A list with an item for each time the flag is given.
    Items(&'static str, Parse),
    /// A list whose items may also be separated by commas.
    Integers,
}

impl Form {
    fn of(kind: &'static InputType) -> Self {
        let item = match kind {
            InputType::Integer { .. } => return Self::Integer,
            InputType::Number { .. } => return Self::Number,
            InputType::Boolean {} => return Self::Boolean,
            InputType::String { choices, .. } => return Self::Text(choices.as_deref()),
            InputType::Box {} => return Self::Parsed(BOX, region),
            InputType::List { item, .. } => item,
        };
        match item {
            Item::Image {} | Item::Audio {} | Item::Video {} => Self::Items("FILE", file),
            Item::GuideImage {} | Item::GuideAudio {} => Self::Items("FRAME:FILE", guide),
            Item::Take {} => Self::Items("FILE:TEXT", take),
            Item::Reference { text: true } => Self::Items("FILE[:TEXT]", reference),
            Item::Reference { text: false } => Self::Items("FILE", voice),
            Item::Integer { .. } => Self::Integers,
            Item::Point { foreground: true } => Self::Items(POINT, point),
            Item::Point { foreground: false } => Self::Items("X,Y", point),
            Item::Box {} => Self::Items(BOX, region),
        }
    }

    fn configure(&self, arg: Arg) -> Arg {
        match self {
            Self::Integer => arg
                .value_parser(value_parser!(i64))
                .allow_negative_numbers(true)
                .value_name("INTEGER"),
            Self::Number => arg
                .value_parser(value_parser!(f64))
                .allow_negative_numbers(true)
                .value_name("NUMBER"),
            Self::Boolean => arg
                .value_parser(value_parser!(bool))
                .num_args(0..=1)
                .default_missing_value("true")
                .value_name("BOOL"),
            Self::Text(None) => arg.value_name("TEXT"),
            Self::Text(Some(choices)) => {
                arg.value_name("TEXT")
                    .value_parser(PossibleValuesParser::new(
                        choices.iter().map(String::as_str),
                    ))
            }
            Self::Parsed(name, _) => arg.value_name(*name),
            Self::Items(name, _) => arg.action(ArgAction::Append).value_name(*name),
            Self::Integers => arg
                .action(ArgAction::Append)
                .value_delimiter(',')
                .value_name("INTEGER,..."),
        }
    }

    /// The value the flag gives the input `id`, if it is given.
    fn read(&self, matches: &ArgMatches, id: &str, flag: &str) -> Result<Option<Value>, String> {
        let items = |parse: Parse| {
            matches
                .get_many::<String>(id)
                .map(|values| values.map(|value| parse(flag, value)).collect())
                .transpose()
        };
        Ok(match self {
            Self::Integer => matches.get_one::<i64>(id).map(|n| json!(n)),
            Self::Number => matches.get_one::<f64>(id).map(|n| json!(n)),
            Self::Boolean => matches.get_one::<bool>(id).map(|b| json!(b)),
            Self::Text(_) => matches.get_one::<String>(id).map(|s| json!(s)),
            Self::Parsed(_, parse) => matches
                .get_one::<String>(id)
                .map(|value| parse(flag, value))
                .transpose()?,
            Self::Items(_, parse) => items(*parse)?,
            Self::Integers => items(integer)?,
        })
    }
}

const BOX: &str = "X0,Y0,X1,Y1";
const POINT: &str = "X,Y[,FOREGROUND]";

fn file(_: &str, value: &str) -> Result<Value, String> {
    Ok(json!({"path": value}))
}

fn voice(_: &str, value: &str) -> Result<Value, String> {
    Ok(json!({"audio": {"path": value}}))
}

fn integer(flag: &str, value: &str) -> Result<Value, String> {
    value
        .parse::<i64>()
        .map(|n| json!(n))
        .map_err(|_| format!("--{flag}: expected INTEGER, got {value:?}"))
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
    let shape = POINT;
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
    let shape = BOX;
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

fn reference(_: &str, value: &str) -> Result<Value, String> {
    Ok(match split_file(value) {
        (path, Some(text)) => json!({"text": text, "audio": {"path": path}}),
        (path, None) => json!({"audio": {"path": path}}),
    })
}

/// The request body: `base` with `kind` set and the flags' inputs over its own.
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
    let given = body
        .entry("inputs")
        .or_insert_with(|| json!({}))
        .as_object_mut()
        .ok_or("--request: inputs: expected an object")?;
    for (key, definition) in &operation.inputs {
        let form = Form::of(&definition.kind);
        if let Some(value) = form.read(matches, &format!("inputs.{key}"), &flag(key))? {
            given.insert(key.clone(), value);
        }
    }
    let given = body
        .entry("components")
        .or_insert_with(|| json!({}))
        .as_object_mut()
        .ok_or("--request: components: expected an object")?;
    for key in operation.components.keys() {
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
    operation: &'static Operation,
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
        let choices = operation.format_choices();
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

#[test]
fn every_kind_takes_its_inputs_and_params_as_flags() {
    for kind in ggen::operations::kinds() {
        let command = crate::cli::command().mut_subcommand("run", |c| with_kind_args(c, kind));
        command.debug_assert();
    }
    let command = crate::cli::command();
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
    let matches = crate::cli::command()
        .mut_subcommand("run", |c| with_kind_args(c, kind))
        .try_get_matches_from(["ggen", "run", kind, "--cfg-scale", "-1"])
        .unwrap();
    let matches = matches.subcommand_matches("run").unwrap();
    let request = request(kind, matches, None, &[], None).unwrap();
    assert_eq!(request["inputs"]["cfgScale"], -1.0);
    assert_eq!(flag("negativePrompt"), "negative-prompt");
}

#[test]
fn takes_and_references_split_the_file_from_the_text() {
    let kind = "fish_drama3/audio.speech";
    let matches = crate::cli::command()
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
        let matches = crate::cli::command()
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
        request(["0,1,2,3", "4,5,6,7"]).unwrap()["inputs"]["boxes"],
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
    let matches = crate::cli::command()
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
