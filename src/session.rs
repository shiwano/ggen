use crate::{error::Error, output::Artifact};
use serde_json::Value;

pub trait Session {
    fn generate(
        &mut self,
        request: &Value,
        progress: &mut dyn FnMut(&str, i64, i64) -> bool,
    ) -> Result<Vec<Artifact>, Error>;
}
