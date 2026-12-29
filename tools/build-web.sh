#!/bin/sh
# Builds the browser version into dist/. Needs: the wasm32 target, wasm-bindgen 0.2.131 and (optional) wasm-opt.
set -e
cd "$(dirname "$0")/.."
cargo build --release --target wasm32-unknown-unknown ${FEATURES:+--features "$FEATURES"}
rm -rf dist && mkdir -p dist
"${WASM_BINDGEN:-wasm-bindgen}" --target web --no-typescript --out-dir dist target/wasm32-unknown-unknown/release/gulp.wasm
if command -v "${WASM_OPT:-wasm-opt}" >/dev/null; then
  "${WASM_OPT:-wasm-opt}" -Oz --strip-debug --strip-producers --enable-bulk-memory --enable-nontrapping-float-to-int --enable-sign-ext --enable-mutable-globals \
    dist/gulp_bg.wasm -o dist/gulp_bg.wasm
fi
mkdir -p dist/assets && cp -r assets/shaders dist/assets/   # the pictures are built into the game
sed "s/const SIZE = 0;/const SIZE = $(wc -c < dist/gulp_bg.wasm);/" web/index.html > dist/index.html
