.PHONY: build test clean deploy

# Build Anchor program
build:
	cd programs/settlement-relayer && anchor build

# Run Anchor tests
test-anchor:
	cd programs/settlement-relayer && anchor test

# Run Rust backend tests
test-rust:
	cd relayer-service && cargo test

# Run all tests
test: test-anchor test-rust

# Clean build artifacts
clean:
	cd programs/settlement-relayer && anchor clean
	cd relayer-service && cargo clean

# Deploy to localnet
deploy-localnet:
	cd programs/settlement-relayer && anchor deploy

# Database migrations (SQLite - tables created automatically on service start)
# Note: SQLite database and tables are created automatically when the service starts.
# No manual migration step is required. This target is kept for compatibility.
migrate:
	@echo "SQLite database is created automatically when the service starts."
	@echo "No manual migration step is required. Run 'make run' to start the service."

# Start relayer service
run:
	cd relayer-service && cargo run

# Format code
fmt:
	cd programs/settlement-relayer && cargo fmt
	cd relayer-service && cargo fmt

# Lint code
lint:
	cd programs/settlement-relayer && cargo clippy
	cd relayer-service && cargo clippy

