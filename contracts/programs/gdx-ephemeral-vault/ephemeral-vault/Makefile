.PHONY: build deploy test lint clean

build:
	anchor build

deploy:
	anchor deploy

test:
	cargo test --manifest-path=./tests/Cargo.toml --test integration_test -- --nocapture

lint:
	cargo clippy --all-targets -- -D warnings
	anchor fmt

clean:
	anchor clean
	cargo clean



