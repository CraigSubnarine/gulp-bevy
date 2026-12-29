# Gulp! (Rust and Bevy)

A rebuild of Gulp! on the Bevy engine: browser first, then Android, then Steam.

**Now:** the whole Sunny Reef, size 1 to 12: the reef fish, the wreck and five shards, oysters, power-ups, mines,
currents, falling rocks, insects and the seabird, the two bonus rounds, the Giant Moray, skills and the four
starters, over a layered reef backdrop. Drag, mouse or keyboard (Space boost, E suck, K skills, P pause).

**Not in yet:** the other seas (and their jellyfish), sound, the leaderboard and playing online.

The game being rebuilt is [threejs-gulp](https://github.com/CraigSubnarine/threejs-gulp) at commit `7f7dfb3`.

## Build for the browser

    rustup target add wasm32-unknown-unknown
    cargo install wasm-bindgen-cli --version 0.2.131
    tools/build-web.sh        # result in dist/; serve that folder to play

`wasm-opt` (from binaryen) is used if it is installed, and makes the download much smaller.

## Test

    cargo test --release      # the rules, and a bot that plays the reef with no window

The numbers in `data/reef.json` come from today's game (`tools/export-art.js`).

## Art

The pictures in `assets/` were saved from today's game by `tools/export-art.js`.
To use your own picture for a fish, see [my-art/README.md](my-art/README.md).
