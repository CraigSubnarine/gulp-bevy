# Gulp! (Rust and Bevy)

A rebuild of Gulp! on the Bevy engine: browser first, then Android, then Steam.

**Now:** the Sunny Reef from size 1 to size 12: the 25 reef fish, eating and growing, the camera pulling back,
depth warnings and hunters, floating rocks, touch and keyboard.

**Next:** shards and the wreck, jellyfish, oysters, power-ups, extras, bonus rounds, the Giant Moray, skills and
the starters.

The game being rebuilt is [threejs-gulp](https://github.com/CraigSubnarine/threejs-gulp) at commit `7f7dfb3`.

## Build for the browser

    rustup target add wasm32-unknown-unknown
    cargo install wasm-bindgen-cli --version 0.2.131
    tools/build-web.sh        # result in dist/; serve that folder to play

`wasm-opt` (from binaryen) is used if it is installed, and makes the download much smaller.

## Test

    cargo test --release      # the rules, and a bot that plays from size 1 to 12 with no window

The numbers in `data/reef.json` come from today's game (`tools/export-art.js`).

## Art

The fish and rocks in `assets/` were saved from today's game by `tools/export-art.js`.
To use your own picture for a fish, see [my-art/README.md](my-art/README.md).
