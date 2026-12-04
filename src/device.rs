use serde_json::{Value, json};

pub struct Device {
    pub id: String,
    pub name: String,
    pub memory_free: usize,
    pub memory_total: usize,
}

impl Device {
    pub fn kind(&self) -> &str {
        crate::backend_kind(&self.id)
    }
}

pub fn devices() -> Vec<Device> {
    #[cfg(feature = "native")]
    {
        crate::ffi::devices()
    }
    #[cfg(not(feature = "native"))]
    {
        vec![Device {
            id: "cpu".into(),
            name: "CPU".into(),
            memory_free: 0,
            memory_total: 0,
        }]
    }
}

pub fn describe(backend: &str) -> Value {
    devices()
        .iter()
        .filter(|device| device.kind() == backend)
        .enumerate()
        .map(|(index, device)| {
            json!({
                "index": index,
                "name": device.name,
                "memoryFree": device.memory_free,
                "memoryTotal": device.memory_total,
            })
        })
        .collect()
}
