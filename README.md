<img src="assets/icon.svg" width="64" height="64" alt="">

# BallsMaker

Seeded geometric avatar generator. Near-black or solid-colour
shapes — circles, squares, triangles, pentagons, hexagons, stars,
capsules, diamonds — with stadium eye cut-outs on off-white.
Emitted as SVG; deterministic per seed, same seed same face.

- `pfp/` — pure-Rust SVG generator, used by
  [verity](https://github.com/Coobyk/verity) bots for their pfps
- `pfp-wasm/` — `extern "C"` WASM wrapper, no wasm-bindgen
- `web/` — preview site, deployed to
  [ballsmaker-wasm.pages.dev](https://ballsmaker-wasm.pages.dev)

## Build

```sh
rustup target add wasm32-unknown-unknown
cargo build -p verity-pfp-wasm --target wasm32-unknown-unknown --release
cp target/wasm32-unknown-unknown/release/verity_pfp_wasm.wasm web/pfp.wasm
```

## Deploy

```sh
wrangler pages deploy web --project-name=ballsmaker-wasm
```
