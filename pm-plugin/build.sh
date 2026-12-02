#!/bin/sh
# Build the flatkvm pm `machine-plugin` and encode it as a WebAssembly component
# named `libvirt.wasm`, replacing pm's own libvirt component.
#
# Requires a Rust toolchain with the `wasm32-unknown-unknown` target installed
# (`rustup target add wasm32-unknown-unknown`, or a Nix rustc with that std)
# and a WebAssembly linker `ld.lld`/`rust-lld` on PATH. Nothing else is needed;
# `encoder/` wraps the core module into a component with no `wasm-tools`.
#
#   ./build.sh            -> dist/libvirt.wasm
set -eu

here=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
cd "$here"

target=wasm32-unknown-unknown
out="$here/dist"
mkdir -p "$out"

cargo build --release --target "$target" -p flatkvm-pm-plugin
cargo build --release -p encoder

module="$here/target/$target/release/flatkvm_pm_plugin.wasm"
"$here/target/release/encoder" "$module" "$out/libvirt.wasm"

echo "built $out/libvirt.wasm"
