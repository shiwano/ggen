use crate::error::Error;
use serde_json::Value;

/// The values of a request, whose schema was checked at submission.
pub(super) trait Fields {
    fn text(&self, key: &str) -> Result<&str, Error>;
    fn number(&self, key: &str) -> Result<f64, Error>;
    fn integer<T: TryFrom<i64>>(&self, key: &str) -> Result<T, Error>;
    fn list(&self, key: &str) -> Result<&[Value], Error>;

    /// The strings of a list.
    fn texts(&self, key: &str) -> Result<Vec<&str>, Error> {
        self.list(key)?
            .iter()
            .map(|item| item.as_str().ok_or_else(|| missing(key)))
            .collect()
    }

    /// The first string of a list.
    fn first(&self, key: &str) -> Result<&str, Error> {
        self.list(key)?
            .first()
            .and_then(Value::as_str)
            .ok_or_else(|| missing(key))
    }
}

fn missing(key: &str) -> Error {
    Error::internal(format!("missing {key}"))
}

impl Fields for Value {
    fn text(&self, key: &str) -> Result<&str, Error> {
        self[key].as_str().ok_or_else(|| missing(key))
    }

    fn number(&self, key: &str) -> Result<f64, Error> {
        self[key].as_f64().ok_or_else(|| missing(key))
    }

    fn integer<T: TryFrom<i64>>(&self, key: &str) -> Result<T, Error> {
        self[key]
            .as_i64()
            .and_then(|value| T::try_from(value).ok())
            .ok_or_else(|| missing(key))
    }

    fn list(&self, key: &str) -> Result<&[Value], Error> {
        self[key]
            .as_array()
            .map(Vec::as_slice)
            .ok_or_else(|| missing(key))
    }
}

#[test]
fn a_value_of_another_type_is_an_internal_error() {
    let request = serde_json::json!({"steps": 300, "images": ["a.png", "b.png"], "takes": [1]});
    assert_eq!(request.integer::<i32>("steps"), Ok(300));
    assert_eq!(request.number("steps"), Ok(300.));
    assert_eq!(request.texts("images"), Ok(vec!["a.png", "b.png"]));
    assert_eq!(request.first("images"), Ok("a.png"));
    assert_eq!(request.integer::<u8>("steps"), Err(missing("steps")));
    assert_eq!(request.text("steps"), Err(missing("steps")));
    assert_eq!(request.first("takes"), Err(missing("takes")));
    assert_eq!(request.texts("takes"), Err(missing("takes")));
    assert_eq!(request.first("audios"), Err(missing("audios")));
    assert_eq!(missing("steps").code, crate::error::Code::Internal);
}
