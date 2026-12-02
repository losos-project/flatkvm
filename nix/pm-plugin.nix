# flatkvm pm `machine-plugin`, output `share/pm/plugins/libvirt.wasm`.
#
# UNVERIFIED scaffold: not built here (lightweight checks only; no `nix build`,
# no network/offline vendoring wired). Mirrors LosOS Desktop's
# nixos/pkgs/pm-plugins.nix two-step build (wasm32 core + encoder). Consume
# from pm-plugins.nix by pointing the `libvirt` entry at this source; do not
# add a second machine-plugin.
{
  lib,
  stdenv,
  rustPlatform,
  rustc,
  cargo,
  lld,
}:

let
  src = lib.fileset.toSource {
    root = ../pm-plugin;
    fileset = lib.fileset.unions [
      ../pm-plugin/Cargo.toml
      ../pm-plugin/Cargo.lock
      ../pm-plugin/src
      ../pm-plugin/wit
      ../pm-plugin/encoder
      ../pm-plugin/build.sh
    ];
  };
  # pm-plugin/Cargo.lock must be committed; no network at build time.
  deps = rustPlatform.importCargoLock { lockFile = ../pm-plugin/Cargo.lock; };
in
stdenv.mkDerivation {
  pname = "flatkvm-pm-plugin";
  version = "0.1.6";
  inherit src;

  nativeBuildInputs = [ rustc cargo lld ];

  configurePhase = ''
    runHook preConfigure
    export CARGO_HOME=$PWD/cargo-home
    mkdir -p "$CARGO_HOME"
    cat > "$CARGO_HOME/config.toml" <<EOF
    [source.crates-io]
    replace-with = "vendored"
    [source.vendored]
    directory = "${deps}"
    EOF
    export CARGO_BUILD_JOBS=1
    runHook postConfigure
  '';

  buildPhase = ''
    runHook preBuild
    cargo build --offline --release --target wasm32-unknown-unknown -p flatkvm-pm-plugin
    cargo build --offline --release -p encoder
    runHook postBuild
  '';

  installPhase = ''
    runHook preInstall
    mkdir -p $out/share/pm/plugins
    ./target/release/encoder \
      target/wasm32-unknown-unknown/release/flatkvm_pm_plugin.wasm \
      $out/share/pm/plugins/libvirt.wasm
    runHook postInstall
  '';

  meta = {
    description = "flatkvm pm machine-plugin replacing pm libvirt.wasm (GPL-3.0)";
    license = lib.licenses.gpl3Only;
    platforms = lib.platforms.linux;
  };
}
