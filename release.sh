#!/usr/bin/env bash
# Builds the .deb. Run gpu.sh once first, so ONNX Runtime is downloaded.
set -e
cd "$(dirname "$0")"

# the same ort-sys folder mistake as in gpu.sh
mkdir -p src-tauri/target/release/build/examples src-tauri/target/release/build/deps

card=$(find "$HOME/.cache/ort.pyke.io" -name libonnxruntime_providers_cuda.so | head -n 1)
[ -n "$card" ] || { echo "Run gpu.sh once first."; exit 1; }
mkdir -p src-tauri/libs
cp "$(dirname "$card")"/libonnxruntime_providers_{shared,cuda}.so src-tauri/libs/

# keeps this PC's folder names (and user name) out of the program
export RUSTFLAGS="--remap-path-prefix=$HOME=/build"
npm run tauri build

echo
echo "Your installers:"
ls -lh src-tauri/target/release/bundle/deb/*.deb
