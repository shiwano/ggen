#![allow(dead_code)]

use serde_json::{Value, json};

fn strict(schema: &mut Value) {
    match schema {
        Value::Object(fields) => {
            if fields.contains_key("properties") && !fields.contains_key("additionalProperties") {
                fields.insert("additionalProperties".into(), json!(false));
            }
            fields.values_mut().for_each(strict);
        }
        Value::Array(items) => items.iter_mut().for_each(strict),
        _ => {}
    }
}

pub fn validator(name: &str, response: bool) -> jsonschema::Validator {
    let mut components = ggen::openapi::openapi()["components"].clone();
    if response {
        strict(&mut components);
    }
    let schema = json!({"$ref": format!("#/components/schemas/{name}"), "components": components});
    jsonschema::draft202012::new(&schema).unwrap()
}

pub fn assert_response(name: &str, instance: &Value) {
    let errors: Vec<_> = validator(name, true)
        .iter_errors(instance)
        .map(|e| format!("{}: {e}", e.instance_path()))
        .collect();
    assert!(errors.is_empty(), "{name} {instance}: {errors:?}");
}

pub fn with_default_components(mut body: Value) -> Value {
    body["components"] = ggen::operations::validate(&body, &[]).unwrap()["components"].clone();
    body
}
