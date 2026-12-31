use std::{
    env, fs,
    hash::{DefaultHasher, Hash, Hasher},
    path::{Path, PathBuf},
    process::Command,
};

fn run(command: &mut Command) {
    assert!(
        command
            .status()
            .unwrap_or_else(|e| panic!("{command:?}: {e}"))
            .success(),
        "{command:?}"
    );
}

fn libvpx(root: &Path) {
    println!("cargo:rerun-if-env-changed=GGEN_LIBVPX_DIR");
    let msvc = env::var("CARGO_CFG_TARGET_ENV").unwrap() == "msvc";
    let dir = if let Some(dir) = env::var_os("GGEN_LIBVPX_DIR") {
        PathBuf::from(dir)
    } else {
        assert!(
            !msvc,
            "set GGEN_LIBVPX_DIR to the directory containing vpxmd.lib"
        );
        let source = Path::new("thirdparty/libvpx").canonicalize().unwrap();
        println!("cargo:rerun-if-changed={}", source.display());
        let build = root.join("libvpx");
        fs::create_dir_all(&build).unwrap();
        let lock = fs::File::create(build.join(".lock")).unwrap();
        lock.lock().unwrap();
        let compiler = cc::Build::new().get_compiler();
        let options = [
            "--enable-pic",
            "--enable-static",
            "--disable-shared",
            "--disable-examples",
            "--disable-tools",
            "--disable-docs",
            "--disable-unit-tests",
            "--disable-install-docs",
            "--disable-vp9-encoder",
            "--disable-webm-io",
            "--disable-libyuv",
        ];
        let x86 = env::var("CARGO_CFG_TARGET_ARCH")
            .unwrap()
            .starts_with("x86");
        let release = fs::read_to_string(source.join("CHANGELOG")).unwrap();
        let configuration = format!(
            "{} {options:?} {x86} {}",
            compiler.path().display(),
            release.lines().next().unwrap_or_default()
        );
        let stamp = build.join("ggen-configuration");
        if fs::read_to_string(&stamp).ok().as_deref() != Some(configuration.as_str()) {
            let mut configure = Command::new("sh");
            configure
                .arg(source.join("configure"))
                .args(options)
                .args(x86.then_some("--as=nasm"))
                .current_dir(&build)
                .env("CC", compiler.path())
                .env("LD", compiler.path())
                .env_remove("AS");
            run(&mut configure);
            fs::write(&stamp, configuration).unwrap();
        }
        run(Command::new("make")
            .arg(format!(
                "-j{}",
                env::var("NUM_JOBS").unwrap_or_else(|_| "4".into())
            ))
            .current_dir(&build));
        build
    };
    cc::Build::new()
        .cpp(true)
        .std("c++17")
        .warnings(false)
        .include("thirdparty/libwebm")
        .include("thirdparty/libvpx")
        .files([
            "thirdparty/libwebm/mkvmuxer/mkvmuxer.cc",
            "thirdparty/libwebm/mkvmuxer/mkvmuxerutil.cc",
            "thirdparty/libwebm/mkvmuxer/mkvwriter.cc",
            "thirdparty/libwebm/mkvparser/mkvparser.cc",
            "src/codec/webm.cc",
        ])
        .compile("ggen_webm");
    println!("cargo:rerun-if-changed=src/codec/webm.cc");
    println!("cargo:rerun-if-changed=thirdparty/libwebm");
    println!("cargo:rustc-link-search=native={}", dir.display());
    println!(
        "cargo:rustc-link-lib=static={}",
        if msvc { "vpxmd" } else { "vpx" }
    );
}

fn source_files(dir: &Path, files: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(dir).unwrap() {
        let entry = entry.unwrap();
        if entry.file_name() == ".git" {
            continue;
        }
        if entry.file_type().unwrap().is_dir() {
            source_files(&entry.path(), files);
        } else {
            files.push(entry.path());
        }
    }
}

fn compile_engine(root: &Path, build: &Path, name: &str, target: &str, options: &[&str]) {
    let source = Path::new("engines").join(name);
    println!("cargo:rerun-if-changed={}", source.display());
    let mut configure = Command::new("cmake");
    configure
        .arg("-S")
        .arg(&source)
        .arg("-B")
        .arg(build)
        .args([
            "-DCMAKE_BUILD_TYPE=Release",
            "-DCMAKE_POSITION_INDEPENDENT_CODE=ON",
        ])
        .args(options);
    for (feature, sd, audio, imaging) in [
        ("CUDA", "SD_CUDA", "ENGINE_ENABLE_CUDA", "GGML_CUDA"),
        ("ROCM", "SD_HIPBLAS", "ENGINE_ENABLE_HIP", "GGML_HIP"),
        ("VULKAN", "SD_VULKAN", "ENGINE_ENABLE_VULKAN", "GGML_VULKAN"),
        ("METAL", "SD_METAL", "ENGINE_ENABLE_METAL", "GGML_METAL"),
    ] {
        let key = match name {
            "audio.cpp" => audio,
            "imaging.cpp" => imaging,
            _ => sd,
        };
        let enabled = env::var_os(format!("CARGO_FEATURE_{feature}")).is_some();
        configure.arg(format!("-D{key}={}", if enabled { "ON" } else { "OFF" }));
    }
    if env::var_os("CARGO_FEATURE_CUDA").is_some() {
        println!("cargo:rerun-if-env-changed=GGEN_NVCC_THREADS");
        let threads = env::var("GGEN_NVCC_THREADS").unwrap_or_else(|_| "0".into());
        configure.arg(format!("-DCMAKE_CUDA_FLAGS=--threads={threads}"));
        configure.arg("-DCMAKE_CUDA_RUNTIME_LIBRARY=Shared");
    }
    if env::var_os("CARGO_FEATURE_ROCM").is_some() {
        println!("cargo:rerun-if-env-changed=HIPARCHS");
        if let Ok(architectures) = env::var("HIPARCHS") {
            configure.arg(format!("-DGPU_TARGETS={architectures}"));
            configure.arg(format!("-DCMAKE_HIP_ARCHITECTURES={architectures}"));
        }
    }
    if name == "imaging.cpp" {
        configure.arg(format!(
            "-DCMAKE_LIBRARY_OUTPUT_DIRECTORY={}",
            build.join("bin").display()
        ));
        println!("cargo:rerun-if-env-changed=GGEN_VULKAN_SHADERC_SOURCE_DIR");
        if let Some(source) = env::var_os("GGEN_VULKAN_SHADERC_SOURCE_DIR") {
            configure.arg(format!(
                "-DGGML_VULKAN_SHADERC_SOURCE_DIR={}",
                Path::new(&source).display()
            ));
        }
    }
    if target == "stable-diffusion" && env::var("CARGO_CFG_TARGET_OS").unwrap() == "linux" {
        let map = root.join("sd.map");
        let script = "{ global: sd_*; local: *; };";
        if fs::read_to_string(&map).ok().as_deref() != Some(script) {
            fs::write(&map, script).unwrap();
        }
        configure.arg(format!(
            "-DCMAKE_SHARED_LINKER_FLAGS=-Wl,--version-script={}",
            map.display()
        ));
    }
    let mut files = Vec::new();
    source_files(&source, &mut files);
    files.sort();
    let mut hasher = DefaultHasher::new();
    files.hash(&mut hasher);
    let configuration = format!(
        "{:?} {:x}",
        configure.get_args().collect::<Vec<_>>(),
        hasher.finish()
    );
    let stamp = build.join("ggen-configuration");
    if !build.join("CMakeCache.txt").exists()
        || fs::read_to_string(&stamp).ok().as_deref() != Some(configuration.as_str())
    {
        let _ = fs::remove_file(&stamp);
        run(&mut configure);
        fs::write(&stamp, configuration).unwrap();
    }
    run(Command::new("cmake")
        .arg("--build")
        .arg(build)
        .args(["--config", "Release", "--target", target, "--parallel"])
        .arg(env::var("CMAKE_BUILD_PARALLEL_LEVEL").unwrap_or_else(|_| "4".into())));
}

fn engine(root: &Path, name: &str, target: &str, options: &[&str], prebuilt_var: &str) {
    println!("cargo:rerun-if-env-changed={prebuilt_var}");
    let build = if let Some(path) = env::var_os(prebuilt_var) {
        let path = PathBuf::from(path);
        println!("cargo:rerun-if-changed={}", path.display());
        path
    } else {
        let build = root.join(name);
        compile_engine(root, &build, name, target, options);
        build
    };
    for path in ["bin", "bin/Release", "Release", ""] {
        println!(
            "cargo:rustc-link-search=native={}",
            build.join(path).display()
        );
    }
    let os = env::var("CARGO_CFG_TARGET_OS").unwrap();
    if os == "linux" || os == "macos" {
        println!(
            "cargo:rustc-link-arg=-Wl,-rpath,{}",
            build.join("bin").display()
        );
    }
    if os == "linux" {
        println!("cargo:rustc-link-arg=-Wl,-rpath,$ORIGIN/../lib");
    }
    println!("cargo:rustc-link-lib=dylib={target}");
}

fn read_text(path: &Path) -> String {
    let text = fs::read(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    String::from_utf8_lossy(&text)
        .replace("\r\n", "\n")
        .trim()
        .to_string()
}

fn licenses(out: &Path, backend: &str, native: bool) {
    println!("cargo:rerun-if-changed=licenses");
    let os = env::var("CARGO_CFG_TARGET_OS").unwrap();
    let index: Vec<serde_json::Value> =
        serde_json::from_str(&read_text(Path::new("licenses/index.json"))).unwrap();
    let applies = |entry: &serde_json::Value, key: &str, value: &str| {
        entry[key]
            .as_array()
            .is_none_or(|values| values.iter().any(|v| v == value))
    };
    let sections = index
        .iter()
        .filter(|entry| native || entry["core"] == true)
        .filter(|entry| applies(entry, "backends", backend) && applies(entry, "os", &os))
        .map(|entry| {
            let texts: Vec<_> = entry["files"]
                .as_array()
                .unwrap()
                .iter()
                .map(|file| {
                    let file = file.as_str().unwrap();
                    println!("cargo:rerun-if-changed={file}");
                    read_text(Path::new(file))
                })
                .collect();
            (entry["name"].as_str().unwrap().to_string(), texts)
        })
        .collect::<Vec<_>>();
    let mut written = std::collections::HashMap::new();
    let mut document = String::new();
    for (heading, texts) in &sections {
        document += &format!("{heading}\n{}\n\n", "=".repeat(heading.chars().count()));
        for text in texts {
            if let Some(first) = written.get(text) {
                document += &format!("The same text as under {first}.\n\n");
            } else {
                written.insert(text, heading);
                document += &format!("{text}\n\n");
            }
        }
        document += "\n";
    }
    document += &fs::read_to_string("licenses/crates.txt").unwrap_or_default();
    fs::write(
        out.join("licenses.txt"),
        document.trim_end().to_string() + "\n",
    )
    .unwrap();
}

/// The families that audio.cpp runs, whose model is a file of a package.
fn audio_families() -> Vec<String> {
    println!("cargo:rerun-if-changed=src/operations");
    let mut families = std::collections::BTreeSet::new();
    for entry in fs::read_dir("src/operations").unwrap() {
        let path = entry.unwrap().path();
        if path.extension() != Some("json".as_ref()) {
            continue;
        }
        let operation: serde_json::Value = serde_json::from_str(&read_text(&path)).unwrap();
        if operation["components"]["model"]["packageFile"].is_string() {
            families.insert(operation["family"].as_str().unwrap().to_owned());
        }
    }
    families.into_iter().collect()
}

/// Writes the list of `families` with the model spec of each.
fn model_specs(out: &Path, families: &[String]) {
    let mut list = String::from("&[\n");
    for family in families {
        let spec = format!("/engines/audio.cpp/model_specs/{family}.json");
        list += &format!(
            "({family:?}, include_str!(concat!(env!(\"CARGO_MANIFEST_DIR\"), {spec:?}))),\n"
        );
    }
    fs::write(out.join("model_specs.rs"), list + "]\n").unwrap();
}

fn target_dir(out: &Path) -> &Path {
    let build = out
        .ancestors()
        .find(|path| path.file_name() == Some("build".as_ref()))
        .unwrap();
    build.parent().unwrap().parent().unwrap()
}

fn main() {
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let target = target_dir(&out);
    let backend = ["cuda", "rocm", "vulkan", "metal"]
        .into_iter()
        .filter(|feature| {
            env::var_os(format!("CARGO_FEATURE_{}", feature.to_uppercase())).is_some()
        })
        .collect::<Vec<_>>()
        .join("-");
    let backend = if backend.is_empty() { "cpu" } else { &backend };
    licenses(&out, backend, env::var_os("CARGO_FEATURE_NATIVE").is_some());
    libvpx(&target.join("thirdparty"));
    if env::var_os("CARGO_FEATURE_NATIVE").is_none() {
        return;
    }
    if env::var("CARGO_CFG_TARGET_OS").unwrap() == "macos" {
        println!("cargo:rustc-link-arg-bin=ggen=-Wl,-rpath,@executable_path/../lib");
    }
    if env::var("CARGO_CFG_TARGET_ENV").unwrap() == "msvc" {
        let manifest = Path::new("src/windows/ggen.manifest")
            .canonicalize()
            .unwrap();
        println!("cargo:rerun-if-changed={}", manifest.display());
        println!("cargo:rustc-link-arg-bin=ggen=/MANIFEST:EMBED");
        println!(
            "cargo:rustc-link-arg-bin=ggen=/MANIFESTINPUT:{}",
            manifest.display()
        );
    }
    let root = target.join("engines").join(backend);
    fs::create_dir_all(&root).unwrap();
    let lock = fs::File::create(root.join(".lock")).unwrap();
    lock.lock().unwrap();
    engine(
        &root,
        "stable-diffusion.cpp",
        "stable-diffusion",
        &[
            "-DSD_BUILD_SHARED_LIBS=ON",
            "-DSD_BUILD_EXAMPLES=OFF",
            "-DSD_WEBP=OFF",
            "-DSD_WEBM=OFF",
            "-DGGML_NATIVE=OFF",
        ],
        "GGEN_PREBUILT_SD",
    );
    let families = audio_families();
    model_specs(&out, &families);
    engine(
        &root,
        "audio.cpp",
        "audiocpp",
        &[
            "-DAUDIOCPP_BUILD_C_API=ON",
            "-DAUDIOCPP_VERSION=v0.9.9",
            "-DENGINE_ENABLE_NATIVE_CPU=OFF",
            "-DENGINE_ENABLE_CPU_ALL_VARIANTS=OFF",
            "-DAUDIOCPP_BUILD_NATIVE_MODEL_MANAGER=OFF",
            "-DAUDIOCPP_MODEL_SET=custom",
            &format!("-DAUDIOCPP_MODELS={}", families.join(",")),
        ],
        "GGEN_PREBUILT_AUDIO",
    );
    engine(
        &root,
        "imaging.cpp",
        "imaging",
        &[
            "-DIMAGING_BUILD_CLI=OFF",
            "-DBUILD_SHARED_LIBS=OFF",
            "-DIMAGING_BUILD_SHARED=ON",
            "-DGGML_NATIVE=OFF",
        ],
        "GGEN_PREBUILT_IMAGING",
    );
    for (name, header, prefix) in [
        (
            "sd",
            "engines/stable-diffusion.cpp/include/stable-diffusion.h",
            "sd_.*",
        ),
        (
            "audio",
            "engines/audio.cpp/include/audiocpp.h",
            "audiocpp_.*",
        ),
        (
            "imaging",
            "engines/imaging.cpp/include/imaging.h",
            "imaging_.*",
        ),
    ] {
        println!("cargo:rerun-if-changed={header}");
        bindgen::Builder::default()
            .header(header)
            .allowlist_function(prefix)
            .allowlist_type(prefix)
            .allowlist_var("SD_TENSOR_.*")
            .default_macro_constant_type(bindgen::MacroTypeVariation::Signed)
            .layout_tests(false)
            .generate()
            .unwrap()
            .write_to_file(out.join(format!("{name}.rs")))
            .unwrap();
    }
}
