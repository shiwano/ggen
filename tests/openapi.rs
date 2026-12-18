use ggen::{
    openapi::openapi,
    output::{OutputWriter, describe, pcm_wav},
};
use serde_json::{Value, json};
use std::{fs, io::Write, path::Path};

mod support;

#[test]
fn committed_document_matches_registry() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("openapi.json");
    if std::env::var_os("UPDATE_OPENAPI").is_some() {
        fs::write(
            &path,
            serde_json::to_string_pretty(openapi()).unwrap() + "\n",
        )
        .unwrap();
    }
    let committed: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    assert!(
        &committed == openapi(),
        "openapi.json is stale; run `make openapi`"
    );
}

fn png(width: u32, height: u32) -> Vec<u8> {
    let mut bytes = Vec::new();
    let mut encoder = png::Encoder::new(&mut bytes, width, height);
    encoder.set_color(png::ColorType::Rgb);
    let mut writer = encoder.write_header().unwrap();
    writer
        .write_image_data(&vec![0; (width * height * 3) as usize])
        .unwrap();
    drop(writer);
    bytes
}

#[test]
fn described_outputs_match_the_schema() {
    let mut out = OutputWriter::new().unwrap();
    let frame = png(2, 2);
    let image = png(3, 1);
    for fps in [Some(json!(24)), None] {
        let outputs = describe(
            "take",
            &[
                out.image_item("frames", 0, |f| f.write_all(&frame))
                    .unwrap(),
                out.image_item("frames", 1, |f| f.write_all(&frame))
                    .unwrap(),
                out.image("image".into(), |f| f.write_all(&image)).unwrap(),
                pcm_wav(&mut out, "audio", 2, 32000, &[0.0, 0.5]).unwrap(),
            ],
            fps.as_ref(),
        )
        .unwrap();
        assert_eq!(outputs[0]["fps"], fps.unwrap_or(Value::Null));
        assert_eq!(outputs[1]["width"], 3);
        for output in outputs.as_array().unwrap() {
            support::assert_response("JobOutput", output);
        }
    }
    let invalid = out.image("image".into(), |f| f.write_all(b"png")).unwrap();
    assert!(describe("take", &[invalid], None).is_err());
}
