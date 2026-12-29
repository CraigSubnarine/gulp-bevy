# Gulp! (Rust and Bevy)

A rebuild of Gulp! on the Bevy engine: browser first, then Android, then Steam.

**Now:** the trial run. One fish that bends as it swims, the joystick, rocks, and a frame-rate readout,
to measure download size and speed on a phone.

**Next:** the Sunny Reef from size 1 to size 12.

The game being rebuilt is [threejs-gulp](https://github.com/CraigSubnarine/threejs-gulp) at commit `7f7dfb3`.

## Build for the browser

    rustup target add wasm32-unknown-unknown
    cargo install wasm-bindgen-cli --version 0.2.131
    tools/build-web.sh        # result in dist/; serve that folder to play

`wasm-opt` (from binaryen) is used if it is installed, and makes the download much smaller.

## Art

The fish and rocks in `assets/` were saved from today's game by `tools/export-art.js`.
To use your own picture for a fish, see [my-art/README.md](my-art/README.md).
