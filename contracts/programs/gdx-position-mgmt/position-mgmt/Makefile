.PHONY: build test clean deploy

# Build Anchor program
build:
	cd programs/position-management && anchor build

# Run Anchor tests
test-anchor:
	cd programs/position-management && anchor test

# Run Rust backend tests
test-rust:
	cd position-service && cargo test

# Run all tests
test: test-anchor test-rust

# Clean build artifacts
clean:
	cd programs/position-management && anchor clean
	cd position-service && cargo clean

# Deploy to localnet
deploy-localnet:
	cd programs/position-management && anchor deploy

# Run database migrations
migrate:
	cd position-service && sqlx migrate run

# Start position service
run:
	cd position-service && cargo run

# Format code
fmt:
	cd programs/position-management && cargo fmt
	cd position-service && cargo fmt

# Lint code
lint:
	cd programs/position-management && cargo clippy
	cd position-service && cargo clippy

