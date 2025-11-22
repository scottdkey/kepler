.PHONY: help build build-cli build-kepler build-kepler-docker dev dev-cli dev-kepler test test-cli clean clean-cli clean-kepler install install-kepler install-global uninstall release release-cli release-kepler

help: ## Show this help message
	@echo 'Usage: make [target]'
	@echo ''
	@echo 'Available targets:'
	@grep -E '^[a-zA-Z_-]+:.*?## .*$$' $(MAKEFILE_LIST) | awk 'BEGIN {FS = ":.*?## "}; {printf "  %-20s %s\n", $$1, $$2}'

build: build-cli build-kepler ## Build all packages
	@echo "✓ All packages built successfully"

build-cli: ## Build kepler CLI (release)
	@echo "Building kepler CLI..."
	cd src-tauri && cargo build --release --bin kepler --features cli --no-default-features
	@echo "✓ kepler CLI built successfully"

build-kepler: ## Build Kepler web app
	@echo "Building Kepler web app..."
	npm run build
	@echo "✓ Kepler web app built successfully"

build-kepler-docker: ## Build Kepler Docker image
	@echo "Building Kepler Docker image..."
	docker build -t kepler:latest .
	@echo "✓ Kepler Docker image built successfully"

dev: dev-cli dev-kepler ## Start development mode for all packages

dev-cli: ## Build kepler CLI (debug, for development)
	@echo "Building kepler CLI (debug)..."
	cd src-tauri && cargo build --bin kepler --features cli --no-default-features
	@echo "✓ kepler CLI built (debug)"

dev-kepler: ## Start Kepler in development mode
	@echo "Starting Kepler in development mode..."
	npm run dev

test: test-cli ## Run all tests
	@echo "✓ All tests passed"

test-cli: ## Run kepler CLI tests
	@echo "Running kepler CLI tests..."
	cd src-tauri && cargo test --features cli
	@echo "✓ kepler CLI tests passed"

clean: clean-cli clean-kepler ## Clean all build artifacts
	@echo "✓ All build artifacts cleaned"

clean-cli: ## Clean kepler CLI build artifacts
	@echo "Cleaning kepler CLI build artifacts..."
	cd src-tauri && cargo clean
	@echo "✓ kepler CLI build artifacts cleaned"

clean-kepler: ## Clean Kepler build artifacts
	@echo "Cleaning Kepler build artifacts..."
	rm -rf node_modules dist
	@echo "✓ Kepler build artifacts cleaned"

install: install-kepler ## Install all dependencies
	@echo "✓ All dependencies installed"

install-kepler: ## Install Kepler dependencies
	@echo "Installing Kepler dependencies..."
	npm install
	@echo "✓ Kepler dependencies installed"

install-global: build-cli ## Install kepler CLI globally
	@echo "Installing kepler CLI globally..."
	@./src-tauri/target/release/kepler cli install

uninstall: ## Uninstall kepler CLI globally
	@echo "Uninstalling kepler CLI..."
	@./src-tauri/target/release/kepler uninstall || echo "Note: kepler binary not found, may already be uninstalled"

release: release-cli release-kepler ## Build release versions of all packages
	@echo "✓ All packages released successfully"

release-cli: build-cli ## Release kepler CLI
	@echo "✓ kepler CLI released"

release-kepler: build-kepler build-kepler-docker ## Release Kepler (web + Docker)
	@echo "✓ Kepler released"

# Convenience aliases
all: build ## Alias for build

# Ensure kepler CLI is built before running commands
ensure-cli: build-cli ## Ensure kepler CLI is built (no-op if already built)
	@echo "✓ kepler CLI is ready"

