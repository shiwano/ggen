{
  description = "ggen inference server";
  inputs.self.submodules = true;
  inputs.nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
  inputs.nixpkgs-go.url = "github:NixOS/nixpkgs/nixos-unstable";

  outputs = { self, nixpkgs, nixpkgs-go }:
    let
      systems = [ "x86_64-linux" "aarch64-linux" "aarch64-darwin" ];
      each = nixpkgs.lib.genAttrs systems;
      packages = each (system:
        let
          pkgs = import nixpkgs { inherit system; config.allowUnfree = true; };
          lib = pkgs.lib;
          build = backend:
            let
              cuda = backend == "cuda";
              rocm = backend == "rocm";
              vulkan = backend == "vulkan";
              shaderc = lib.importJSON ./engines/imaging.cpp/external/ggml/src/ggml-vulkan/cmake/shaderc/sources.json;
              fetchShaderc = name: pkgs.fetchurl { inherit (shaderc.${name}) url sha256; };
              shadercSources = pkgs.runCommand "ggml-vulkan-shaderc-sources" { } ''
                mkdir -p $out/third_party/glslang $out/third_party/spirv-tools $out/third_party/spirv-headers
                tar -xzf ${fetchShaderc "shaderc"} -C $out --strip-components=1
                tar -xzf ${fetchShaderc "glslang"} -C $out/third_party/glslang --strip-components=1
                tar -xzf ${fetchShaderc "spirv-tools"} -C $out/third_party/spirv-tools --strip-components=1
                tar -xzf ${fetchShaderc "spirv-headers"} -C $out/third_party/spirv-headers --strip-components=1
              '';
            in pkgs.rustPlatform.buildRustPackage {
              pname = "ggen";
              version = (lib.importTOML ./Cargo.toml).package.version;
              src = lib.fileset.toSource {
                root = ./.;
                fileset = lib.fileset.difference ./. (lib.fileset.unions [
                  ./README.md
                  ./AGENTS.md
                  ./CLAUDE.md
                  ./.github
                  (lib.fileset.maybeMissing ./clients)
                  (lib.fileset.fileFilter (file: file.hasExt "py") ./tests/models)
                ]);
              };
              cargoLock.lockFile = ./Cargo.lock;
              buildFeatures = lib.optional (backend != "cpu") backend;
              nativeBuildInputs = [ pkgs.cmake pkgs.pkg-config pkgs.nasm pkgs.perl pkgs.rustPlatform.bindgenHook ]
                ++ lib.optionals cuda [ pkgs.cudaPackages_12_9.cuda_nvcc pkgs.autoAddDriverRunpath ]
                ++ lib.optionals vulkan [ pkgs.glslang pkgs.shaderc ]
                ++ lib.optionals rocm [ pkgs.rocmPackages.clr ];
              buildInputs = lib.optionals pkgs.stdenv.hostPlatform.isDarwin [ pkgs.llvmPackages.openmp ]
                ++ lib.optionals cuda [ pkgs.cudaPackages_12_9.cudatoolkit ]
                ++ lib.optionals vulkan [ pkgs.vulkan-headers pkgs.vulkan-loader ]
                ++ lib.optionals rocm (with pkgs.rocmPackages; [ hipblas rocblas hipcub rocprim rocm-device-libs rocm-comgr rocm-runtime ]);
              env = lib.optionalAttrs cuda { CUDAARCHS = if pkgs.stdenv.hostPlatform.isAarch64 then "121" else "120"; }
                // lib.optionalAttrs vulkan { GGEN_VULKAN_SHADERC_SOURCE_DIR = "${shadercSources}"; };
              postPatch = "patchShebangs thirdparty/libvpx";
              dontUseCmakeConfigure = true;
              preBuild = lib.optionalString cuda ''
                export CMAKE_BUILD_PARALLEL_LEVEL="''${CMAKE_BUILD_PARALLEL_LEVEL:-$NIX_BUILD_CORES}"
              '';
              passthru = { inherit backend; };
              doCheck = backend == "cpu";
              checkFlags = [ "--skip=readme_requirements_match_client_manifests" ];
              doInstallCheck = pkgs.stdenv.hostPlatform.isDarwin;
              installCheckPhase = ''
                "$out/bin/ggen" --help > /dev/null
              '';
              postInstall = ''
                mkdir -p $out/lib
                for engine in stable-diffusion.cpp audio.cpp imaging.cpp; do
                  engineDir=$(find target -type d -path "*/engines/*/$engine/bin" -print -quit)
                  find "$engineDir" -maxdepth 1 \( -name '*.so*' -o -name '*.dylib' \) -exec cp -P {} $out/lib/ \;
                done
              '' + lib.optionalString pkgs.stdenv.hostPlatform.isLinux ''
                server="$out/bin/ggen"
                runtime=$(patchelf --print-rpath "$server" | tr ':' '\n' | sed '/^\/build\//d' | paste -sd:)
                patchelf --set-rpath "$out/lib:$runtime" "$server"
              '';
            };
          backends = if pkgs.stdenv.hostPlatform.isDarwin then [ "metal" ]
            else if pkgs.stdenv.hostPlatform.isAarch64 then [ "cpu" "cuda" ]
            else [ "cpu" "cuda" "rocm" "vulkan" ];
          variants = lib.genAttrs backends build;
        in variants // { default = if pkgs.stdenv.hostPlatform.isDarwin then variants.metal else variants.cpu; });
    in {
      inherit packages;
      checks.x86_64-linux.cpu = packages.x86_64-linux.cpu;
      checks.aarch64-linux.cpu = packages.aarch64-linux.cpu;
      checks.aarch64-darwin.metal = packages.aarch64-darwin.metal;
      devShells = each (system:
        let
          pkgs = nixpkgs.legacyPackages.${system};
          gh-actions-lock =
            let
              version = "0.4.0";
              dist = {
                x86_64-linux = { suffix = "linux-amd64"; sha256 = "f9da98f2a6e9e0ae77deadf9a2319a8a86bb002b541cc3203b247cc59fb04842"; };
                aarch64-linux = { suffix = "linux-arm64"; sha256 = "7de0e440274688b8ddcbb6f44ce686aaebbe17a54a3052ebc11d4bae9f641fa2"; };
                aarch64-darwin = { suffix = "darwin-arm64"; sha256 = "5934d40f8cc78ed3e9be15ba43fc82c2432cbf3aa088107f923878df07099bec"; };
              }.${system};
            in pkgs.stdenvNoCC.mkDerivation {
              pname = "gh-actions-lock";
              inherit version;
              src = pkgs.fetchurl {
                url = "https://github.com/github/gh-actions-lock/releases/download/v${version}/${dist.suffix}";
                inherit (dist) sha256;
              };
              dontUnpack = true;
              installPhase = ''
                runHook preInstall
                install -Dm755 $src $out/bin/gh-actions-lock
                runHook postInstall
              '';
              meta.mainProgram = "gh-actions-lock";
            };
        in builtins.mapAttrs (_: package: pkgs.mkShell ({
            inputsFrom = [ package ];
            packages = [ pkgs.python3 pkgs.clippy pkgs.ccache pkgs.nodejs_24 pkgs.ruby_3_4 pkgs.php85 pkgs.php85Packages.composer pkgs.uv pkgs.ffmpeg-headless pkgs.dotnet-sdk_10 pkgs.jdk21_headless pkgs.clang-tools pkgs.crane pkgs.podman nixpkgs-go.legacyPackages.${system}.go_1_27 gh-actions-lock ]
              ++ pkgs.lib.optionals pkgs.stdenv.hostPlatform.isLinux [ pkgs.nvidia-container-toolkit pkgs.nvidia-container-toolkit.tools ];
            GGEN_BACKEND = package.backend;
            CMAKE_C_COMPILER_LAUNCHER = "ccache";
            CMAKE_CXX_COMPILER_LAUNCHER = "ccache";
            CMAKE_CUDA_COMPILER_LAUNCHER = "ccache";
            CMAKE_HIP_COMPILER_LAUNCHER = "ccache";
            CCACHE_NOHASHDIR = "1";
            shellHook = ''
              export CCACHE_BASEDIR="$PWD"
              unset GOROOT GOBIN
              if git rev-parse --git-dir >/dev/null 2>&1; then
                git config --local core.hooksPath scripts/git-hooks
              fi
            '' + nixpkgs.lib.optionalString (package ? CUDAARCHS) ''
              for driver in /run/opengl-driver/lib /usr/lib/wsl/lib; do
                if [ -d "$driver" ]; then
                  export LD_LIBRARY_PATH="$driver''${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
                fi
              done
            '';
          }
          // nixpkgs.lib.optionalAttrs (package ? CUDAARCHS) {
            inherit (package) CUDAARCHS;
          })) packages.${system});
    };
}
