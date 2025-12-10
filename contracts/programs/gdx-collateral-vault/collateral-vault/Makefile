.PHONY: build deploy test lint clean

build:
	anchor build

deploy:
	anchor deploy

test:
	anchor test
	cargo test --test integration_test

lint:
	cargo clippy --all-targets -- -D warnings
	anchor fmt

clean:
	anchor clean
	cargo clean

