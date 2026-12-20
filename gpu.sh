#!/usr/bin/env bash
# Starts the app while developing. The app itself offers to download NVIDIA's libraries.
set -e
cd "$(dirname "$0")"

# ort-sys 2.0.0-rc.10 guesses the wrong folder with newer Cargo: it crashes if these are
# missing, and leaves the graphics card files where the app does not look for them.
mkdir -p src-tauri/target/debug/build/examples src-tauri/target/debug/build/deps
card=$(find "$HOME/.cache/ort.pyke.io" -name libonnxruntime_providers_cuda.so 2>/dev/null | head -n 1)
if [ -n "$card" ]; then
    ln -sf "$(dirname "$card")"/libonnxruntime_providers_*.so src-tauri/target/debug/
fi

export LD_LIBRARY_PATH="$PWD/src-tauri/target/debug:$LD_LIBRARY_PATH"
npm run tauri dev
