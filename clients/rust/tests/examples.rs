mod support;

use std::path::Path;

use ggen_rs::{
    GGen, Krea2ImageGenerate, Krea2ImageGenerateInputs, Krea2ImageGenerateParams,
    Ltx2VideoGenerate, Ltx2VideoGenerateInputs, Qwen3TtsAudioSpeech, Qwen3TtsAudioSpeechInputs,
};

/// The Rust example of LIBRARY_API.md, with its files in `dir`.
async fn run_examples(ggen: GGen, dir: &Path) -> Result<(), Box<dyn std::error::Error>> {
    let teapot = ggen
        .generate(Krea2ImageGenerate {
            inputs: Krea2ImageGenerateInputs {
                prompt: "A white ceramic teapot.".into(),
                width: 1280,
                height: 720,
            },
            params: Krea2ImageGenerateParams {
                seed: Some(1234567),
                ..Default::default()
            },
            ..Default::default()
        })
        .await?;
    teapot.image.save(dir.join("teapot.png")).await?;

    let speech = ggen
        .generate(Qwen3TtsAudioSpeech {
            inputs: Qwen3TtsAudioSpeechInputs {
                prompt: "How are you today?".into(),
                audios: vec![dir.join("voice.wav").into()],
                reference_text: Some("Good morning.".into()),
            },
            ..Default::default()
        })
        .await?;
    speech.audio.save(dir.join("speech.wav")).await?;

    let steam = ggen
        .generate(Ltx2VideoGenerate {
            inputs: Ltx2VideoGenerateInputs {
                prompt: "Steam rises from the spout.".into(),
                images: vec![dir.join("teapot.png").into()],
                width: 768,
                height: 448,
                ..Default::default()
            },
            ..Default::default()
        })
        .on_progress(|p| println!("{} {:?} {}/{}", p.status, p.stage, p.completed, p.total));
    tokio::select! {
        steam = steam => {
            if let Some(video) = steam?.video {
                video.save(dir.join("teapot.webm")).await?;
            }
        }
        _ = tokio::signal::ctrl_c() => {}
    }

    ggen.close().await;
    Ok(())
}

#[tokio::test(flavor = "multi_thread")]
async fn the_library_api_examples_run() {
    let mut dirs = support::Dirs::default();
    let dir = dirs.new_dir();
    std::fs::copy(support::media("voice.wav"), dir.join("voice.wav")).unwrap();
    let ggen = dirs.fake().open().await.unwrap();
    run_examples(ggen, &dir).await.unwrap();
    for name in ["teapot.png", "speech.wav", "teapot.webm"] {
        let size = std::fs::metadata(dir.join(name)).map(|m| m.len());
        assert!(
            size.as_ref().is_ok_and(|size| *size > 0),
            "{name}: {size:?}"
        );
    }
}
