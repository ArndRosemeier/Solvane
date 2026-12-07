# The listening page

The song weaver and the town musicians' pieces in a browser: the `song` crate built as a
WebAssembly module, with `data/music.json` and `data/classes/bard.json` built in. The page
plays what the game plays.

- `src/lib.rs`: what the page calls (plain C functions, no bindings generator).
- `site/index.html`, `main.js`: the page. `processor.js`: the audio thread, which runs the
  weaver. `piece-worker.js`: a worker that writes and renders a piece.

## Build

```bash
rustup target add wasm32-unknown-unknown
cargo build --release -p solvane_song_web --target wasm32-unknown-unknown
cp target/wasm32-unknown-unknown/release/solvane_song_web.wasm song/web/site/song.wasm
```

`site/song.wasm` is build output and not in git. Serve `site/` with any web server
(`python3 -m http.server -d song/web/site`), or publish the five files as an artifact.

Published: https://claude.ai/artifact/MHj2gF9WvcAKc2FV4LDUrR
