<img src="assets/icon.svg" width="64" height="64" alt="">

# BallsMaker

Seeded geometric avatar generator. Regular shapes — circles,
squares, triangles, pentagons, hexagons, stars, capsules, diamonds —
in ink or a seeded colour, on a light or dark field, with stadium
eye cut-outs. Emitted as SVG; deterministic per seed, same seed
same face.

- `pfp/` — pure-Rust SVG generator, used by
  [verity](https://github.com/Coobyk/verity) bots for their pfps
- `pfp-wasm/` — `extern "C"` WASM wrapper, no wasm-bindgen
- `web/` — preview site, deployed to
  [ballsmaker-wasm.pages.dev](https://ballsmaker-wasm.pages.dev).
  The site overlays DOM eyes (cursor-tracking, blinking, emotions)
  on body-only renders; downloads bake the eyes in.

## Build

```sh
rustup target add wasm32-unknown-unknown
make web    # builds the wasm and copies it into web/
```

## Preview locally

The site fetches `pfp.wasm`, so it needs HTTP:

```sh
cd web && python3 -m http.server
```

## Deploy

```sh
make deploy    # make web + wrangler pages deploy
```

## Test

```sh
make test    # or: cargo test
```
