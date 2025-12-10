.PHONY: build test deploy clean lint

build:
	cd programs/oracle-integration && anchor build

test:
	cd programs/oracle-integration && anchor test

deploy:
	cd programs/oracle-integration && anchor deploy

clean:
	cd programs/oracle-integration && anchor clean
	cargo clean

lint:
	cargo clippy --all-targets -- -D warnings

