// Code generated from openapi.json by tests/kinds.rs. DO NOT EDIT.

use ggen_rs::{File, Output};
use serde_json::{Value, json};

pub fn view(output: &Output) -> Value {
    match output {
        Output::Audio(o) => {
            json!({ "type": "audio", "mediaType": o.media_type, "channels": o.channels, "sampleRate": o.sample_rate })
        }
        Output::Beats(o) => json!({ "type": "beats", "mediaType": o.media_type }),
        Output::Cameras(o) => json!({ "type": "cameras", "mediaType": o.media_type }),
        Output::Caption(o) => json!({ "type": "caption", "mediaType": o.media_type }),
        Output::Classes(o) => json!({ "type": "classes", "mediaType": o.media_type }),
        Output::Detections(o) => json!({ "type": "detections", "mediaType": o.media_type }),
        Output::Embedding(o) => json!({ "type": "embedding", "mediaType": o.media_type }),
        Output::Faces(o) => json!({ "type": "faces", "mediaType": o.media_type }),
        Output::Image(o) => {
            json!({ "type": "image", "mediaType": o.media_type, "height": o.height, "width": o.width })
        }
        Output::Images(o) => {
            json!({ "type": "images", "mediaType": o.media_type, "count": o.count, "fps": o.fps, "height": o.height, "width": o.width })
        }
        Output::Intrinsics(o) => json!({ "type": "intrinsics", "mediaType": o.media_type }),
        Output::Poses(o) => json!({ "type": "poses", "mediaType": o.media_type }),
        Output::Raster(o) => {
            json!({ "type": "raster", "mediaType": o.media_type, "byteOrder": o.byte_order, "channels": o.channels, "count": o.count, "dtype": o.dtype, "fps": o.fps, "height": o.height, "layout": o.layout, "width": o.width })
        }
        Output::Shots(o) => json!({ "type": "shots", "mediaType": o.media_type }),
        Output::Tracks(o) => json!({ "type": "tracks", "mediaType": o.media_type }),
        Output::Trajectories(o) => json!({ "type": "trajectories", "mediaType": o.media_type }),
        Output::Transcript(o) => json!({ "type": "transcript", "mediaType": o.media_type }),
        Output::Video(o) => {
            json!({ "type": "video", "mediaType": o.media_type, "audio": o.audio, "count": o.count, "fps": o.fps, "height": o.height, "width": o.width })
        }
    }
}

pub fn files(output: &Output) -> Vec<&File> {
    match output {
        Output::Audio(o) => vec![&o.file],
        Output::Beats(o) => vec![&o.file],
        Output::Cameras(o) => vec![&o.file],
        Output::Caption(o) => vec![&o.file],
        Output::Classes(o) => vec![&o.file],
        Output::Detections(o) => vec![&o.file],
        Output::Embedding(o) => vec![&o.file],
        Output::Faces(o) => vec![&o.file],
        Output::Image(o) => vec![&o.file],
        Output::Images(o) => o.items.iter().map(|i| &i.file).collect(),
        Output::Intrinsics(o) => vec![&o.file],
        Output::Poses(o) => vec![&o.file],
        Output::Raster(o) => vec![&o.file],
        Output::Shots(o) => vec![&o.file],
        Output::Tracks(o) => vec![&o.file],
        Output::Trajectories(o) => vec![&o.file],
        Output::Transcript(o) => vec![&o.file],
        Output::Video(o) => vec![&o.file],
    }
}

/// What `read` of `output` gives, as JSON.
pub async fn contents(output: &Output) -> std::io::Result<Value> {
    Ok(match output {
        Output::Beats(o) => json!(o.read().await?),
        Output::Cameras(o) => json!(o.read().await?),
        Output::Caption(o) => json!(o.read().await?),
        Output::Classes(o) => json!(o.read().await?),
        Output::Detections(o) => json!(o.read().await?),
        Output::Embedding(o) => json!(o.read().await?),
        Output::Faces(o) => json!(o.read().await?),
        Output::Intrinsics(o) => json!(o.read().await?),
        Output::Poses(o) => json!(o.read().await?),
        Output::Shots(o) => json!(o.read().await?),
        Output::Tracks(o) => json!(o.read().await?),
        Output::Trajectories(o) => json!(o.read().await?),
        Output::Transcript(o) => json!(o.read().await?),
        other => panic!("{other:?} has no contents to read"),
    })
}
