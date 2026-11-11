WASM := target/wasm32-unknown-unknown/release/verity_pfp_wasm.wasm
SRC := $(wildcard pfp/src/*.rs pfp-wasm/src/*.rs) pfp/Cargo.toml pfp-wasm/Cargo.toml

test:
	cargo test

# rebuild the site's wasm whenever the renderer changes
web: $(WASM)
	cp $(WASM) web/pfp.wasm

$(WASM): $(SRC)
	cargo build -p verity-pfp-wasm --target wasm32-unknown-unknown --release

deploy: web
	wrangler pages deploy web --project-name=ballsmaker-wasm

.PHONY: test web deploy
