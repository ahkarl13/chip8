.PHONY: play render skull test fmt clippy build clean

play:                  ## play the bouncer demo in a window
	cargo run --release --features gui --bin chip8 -- bouncer

skull:                 ## show the static skull
	cargo run --release --features gui --bin chip8 -- skull

render:                ## render the demo gif + still png (headless)
	cargo run --release --bin chip8-render -- bouncer --out docs/demo.gif --png docs/frame.png

test:
	cargo test

fmt:
	cargo fmt

clippy:
	cargo clippy --all-targets -- -D warnings

build:
	cargo build --release

clean:
	cargo clean
