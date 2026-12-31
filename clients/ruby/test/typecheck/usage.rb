# frozen_string_literal: true

# Checked by Steep, not run: the generated signatures type each kind's request and outputs.
GGen.open(engine: "fake", prune_binaries: false) do |ggen|
  image = ggen.run("krea2/image.generate", inputs: { prompt: "A teapot.", width: 1280, height: 720,
                                                     steps: 4, cfgScale: 1.5 })
  image[:image].save("teapot.png")
  image.fetch("image").width
  image.each { |name, output| puts name, output.media_type } if image.key?(:image)
  image.map(&:first).first&.to_s
  image => { image: teapot }
  teapot.save("teapot.png")

  speech = ggen.submit("qwen3_tts/audio.speech",
                       inputs: { prompt: "Hello.", references: [{ audio: "voice.wav" }] }) do |progress|
    progress.fraction&.floor
  end
  speech.result[:audio].sample_rate

  transcript = ggen.run("qwen3_asr/audio.transcribe", inputs: { audios: ["speech.wav"] })[:transcript].parse
  transcript.spans.each { |span| puts span.text, span.start, span.end } if transcript.language

  beats = ggen.run("beat_this/audio.beats", inputs: { audios: ["song.wav"] })[:beats].parse
  beats.downbeats.each { |time| puts time.round }

  photo = { images: ["room.png"] } # : GGen::Kinds::moge3_image_geometry_inputs
  estimate = ggen.run("moge3/image.geometry", inputs: photo)
  puts estimate[:depth].channels, estimate[:depth].byte_order
  estimate[:intrinsics].parse.matrix.first&.sum
  ggen.run("siglip2/image.embed", inputs: { images: ["room.png"] })[:embedding].parse.vector.sum
  ggen.run("rf_detr/image.detect", inputs: { images: ["room.png"] })[:detections].parse.detections.each do |detection|
    puts detection.label, detection.score.round(2)
    ggen.run("sam/image.segment", inputs: { images: ["room.png"], box: detection.box })
  end
  ggen.run("transnet2/video.shots", inputs: { videos: ["clip.webm"] })[:shots].parse.shots.each do |shot|
    puts shot.end - shot.start
  end
  ggen.run("rf_detr/video.track", inputs: { videos: ["clip.webm"] })[:tracks].parse.tracks.each do |track|
    puts track.id, track.label, track.boxes.map(&:frame).max
  end
  ggen.run("rtmw/image.pose", inputs: { images: ["room.png"], drawFace: false })[:poses].parse.poses.each do |pose|
    puts pose.keypoints.sum(&:score)
  end
  ggen.run("yunet/image.detect", inputs: { images: ["room.png"] })[:faces].parse.faces.each do |face|
    puts face.box[:x0], face.landmarks.first&.x, face.score
  end
  puts ggen.run("git/image.caption", inputs: { images: ["room.png"] })[:caption].parse.text
  ggen.run("videomae/video.classify", inputs: { videos: ["clip.webm"] })[:classes].parse.classes.each do |found|
    puts found.label, found.score
  end
  moved = ggen.run("cotracker3/video.track", inputs: { videos: ["clip.webm"], points: [{ x: 4, y: 2 }] })
  moved[:trajectories].parse.trajectories.each do |trajectory|
    puts trajectory.positions.count(&:visible)
  end
  scene = ggen.run("depth_anything3:video/video.geometry", inputs: { videos: ["clip.webm"] })
  puts scene[:points].count, scene[:cameras].parse.cameras.first&.extrinsics&.dig(0, 3)
  ggen.run("sam/image.segment", inputs: { images: ["room.png"], points: [{ x: 4, y: 2, foreground: false }],
                                          box: { x0: 0, y0: 0, x1: 8, y1: 8 } })

  video = ggen.run("ltx2/video.generate", inputs: { prompt: "Steam.", width: 768, height: 448 })
  video[:video].audio&.channels

  steam = { prompt: "Steam.", width: 768, height: 448 } # : GGen::Kinds::ltx2_video_generate_inputs
  frames = ggen.run("ltx2/video.generate", inputs: steam, formats: { images: "png" })
  frames[:frames].items.first&.save("frame.png")
  beside = ggen.run("ltx2/video.generate", inputs: steam, formats: { video: "webm", frames: [0, -1] })
  puts beside[:video].count, beside[:frames].items.size
  frame = ggen.run("ltx2/video.generate", inputs: steam, formats: { image: "png", frame: 3 })
  frame[:image].save("frame.png")
  audio = ggen.run("ltx2/video.generate", inputs: steam, formats: { audio: "ogg" })
  audio[:audio].channels
  values = ggen.run("video_depth_anything/video.geometry",
                    inputs: { videos: [{ path: "clip.webm" }] }, formats: { raster: "f32" })
  values[:depth].count
  named = ggen.run("sam3_1/video.segment", inputs: { videos: [{ path: "clip.webm" }], prompt: "cup" })
  [named[:video], named[:tracks]]
  formats = ENV.key?("FRAMES") ? { images: "png" } : {} # : GGen::Kinds::ltx2_video_generate_formats
  either = ggen.run("ltx2/video.generate", inputs: steam, formats: formats)
  either.fetch(:video) if either.is_a?(GGen::Kinds::Ltx2VideoGenerate)

  ref = ggen.run(:"minimax_h3:ref2va/video.generate",
                 inputs: { prompt: "A dance.", width: 768, height: 448,
                           videos: ["clip.webm", { frames: [Pathname("a.png"), "b.png"], fps: 24 }],
                           guideImages: [{ frame: 0, path: "first.png" }] })
  ref[:video].count

  ggen.fetch("krea2/image.generate",
             components: { diffusionModel: { loras: [{ file: "style.safetensors", strength: 0.8 }] } },
             verify: true) do |progress|
    progress.status.upcase
  end
end

GGen.bundle(models: ["krea2/image.generate", { kind: "qwen3_tts/audio.speech", components: {} }],
            platform: "windows-x86_64", backends: %w[vulkan cpu], binary_dir: "dist/ggen",
            model_dir: "dist/models", verify: true) do |kind, progress|
  puts kind, progress.fraction
end

GGen.serve(engine: "fake", host: "0.0.0.0", port: 8080, api_key: "secret") do |server|
  GGen.open(url: server.url, api_key: "secret") { |ggen| ggen.health[:backend] }
  server.port.succ
end
server = GGen.serve(backend: "cpu")
server.wait
server.close

GGen.open(runpod: { gpu: ["NVIDIA A40", "NVIDIA L40S"], name: "studio", container_disk: 50, unused_timeout: 600 },
          api_key: "ggen_secret", hf_token: "hf", on_provision: ->(p) { puts p.status, p.elapsed_ms }) do |ggen|
  ggen.health[:backend]
end
GGen.instances(runpod_api_key: "key").each { |instance| instance.jobs&.succ }
GGen.instances.map(&:url).each { |url| GGen.open(url: url, api_key: "ggen_secret").close }
GGen.stop_instances(["studio"], force: true).map(&:created_at)
GGen.stop_instances
