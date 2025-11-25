.PHONY: help build build-cli build-kepler clean clean-all install install-deps verify-env kepler-kill kill kill-all kill-kepler kill-cargo kill-npm list-processes clean-pids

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

build-install: build-cli ## Build and install kepler CLI globally (independent of kepler CLI)
	@echo "Installing kepler CLI globally..."
	@mkdir -p ~/bin
	@cp src-tauri/target/release/kepler ~/bin/kepler
	@chmod +x ~/bin/kepler
	@echo "✓ Installed kepler to ~/bin/kepler"
	@echo "Make sure ~/bin is in your PATH"

build-install-binary: build-cli ## Build kepler CLI and install using kepler's own install command
	@echo "Building kepler CLI..."
	@cd src-tauri && cargo build --release --bin kepler --features cli --no-default-features
	@echo "Installing kepler CLI using kepler build --install..."
	@./src-tauri/target/release/kepler build --install || \
		(echo "⚠ kepler build --install failed, falling back to manual install..." && \
		 $(MAKE) build-install)
	@echo "✓ kepler CLI installed successfully"

build-kepler: ## Build Kepler web app
	@echo "Building Kepler web app..."
	npm run build
	@echo "✓ Kepler web app built successfully"

test: test-cli ## Run all tests
	@echo "✓ All tests passed"

test-cli: ## Run kepler CLI tests
	@echo "Running kepler CLI tests..."
	cd src-tauri && cargo test --features cli
	@echo "✓ kepler CLI tests passed"

clean: clean-all ## Clean all build artifacts (alias for clean-all)

clean-all: clean-cli clean-kepler clean-cargo ## Clean all build artifacts (Rust, Node, Cargo)
	@echo "✓ All build artifacts cleaned"

clean-cli: ## Clean kepler CLI build artifacts
	@echo "Cleaning kepler CLI build artifacts..."
	cd src-tauri && cargo clean
	@echo "✓ kepler CLI build artifacts cleaned"

clean-kepler: ## Clean Kepler web app build artifacts
	@echo "Cleaning Kepler web app build artifacts..."
	rm -rf node_modules dist
	@echo "✓ Kepler web app build artifacts cleaned"

clean-cargo: ## Clean Cargo build artifacts
	@echo "Cleaning Cargo build artifacts..."
	cd src-tauri && rm -rf target
	@echo "✓ Cargo build artifacts cleaned"

install: install-deps build-install-binary ## Build and install kepler CLI binary, install npm dependencies
	@echo "✓ Installation complete"
	@echo ""
	@echo "To use kepler, reload your shell config:"
	@echo "  source ~/.zshenv && source ~/.zshrc"
	@echo "Or restart your terminal"
	@echo ""
	@echo "Then verify installation:"
	@echo "  which kepler"

install-deps: install-rust install-npm ## Install all dependencies (Rust crates and npm packages)
	@echo "✓ All dependencies installed"

install-rust: ## Install Rust dependencies (crates)
	@echo "Installing Rust dependencies..."
	cd src-tauri && cargo fetch
	@echo "✓ Rust dependencies installed"

install-npm: ## Install npm dependencies
	@echo "Installing npm dependencies..."
	npm install
	@echo "✓ npm dependencies installed"

verify-env: ## Verify environment variables are set correctly
	@echo "Verifying environment configuration..."
	@if [ ! -f .env ]; then \
		echo "⚠ Warning: .env file not found"; \
		echo "  Create a .env file in the project root with required variables"; \
		echo "  See docs/CONFIGURATION.md for required variables"; \
	else \
		echo "✓ .env file found"; \
	fi
	@echo "Checking required environment variables..."
	@if [ -f .env ]; then \
		. .env 2>/dev/null || true; \
	fi
	@MISSING=0; \
	if [ -z "$$BASE_DOMAIN" ]; then \
		echo "  ⚠ BASE_DOMAIN is not set"; \
		MISSING=1; \
	else \
		echo "  ✓ BASE_DOMAIN=$$BASE_DOMAIN"; \
	fi; \
	if [ -z "$$DOCKER_HOSTS" ] && [ -z "$$SERVERS" ]; then \
		echo "  ⚠ DOCKER_HOSTS or SERVERS is not set"; \
		MISSING=1; \
	else \
		if [ -n "$$DOCKER_HOSTS" ]; then \
			echo "  ✓ DOCKER_HOSTS=$$DOCKER_HOSTS"; \
		else \
			echo "  ✓ SERVERS=$$SERVERS"; \
		fi; \
	fi; \
	if [ -z "$$SSH_USER" ]; then \
		echo "  ⚠ SSH_USER is not set (defaults to 'root')"; \
	else \
		echo "  ✓ SSH_USER=$$SSH_USER"; \
	fi; \
	if [ $$MISSING -eq 1 ]; then \
		echo ""; \
		echo "⚠ Some required environment variables are missing"; \
		echo "  See docs/CONFIGURATION.md for required variables"; \
		exit 1; \
	else \
		echo ""; \
		echo "✓ All required environment variables are set"; \
	fi

kepler-kill: ## Run kepler kill command to force kill all kepler processes
	@echo "Running kepler kill command..."
	@if command -v kepler >/dev/null 2>&1; then \
		kepler kill || echo "Note: kepler kill command failed or no processes found"; \
	else \
		echo "⚠ kepler CLI not found in PATH, using make kill-kepler instead"; \
		$(MAKE) kill-kepler; \
	fi

kill: kill-all ## Alias for kill-all

kill-all: kill-kepler kill-cargo kill-npm clean-pids ## Kill all stuck development processes (kepler, cargo, npm)
	@echo "✓ All development processes killed"

kill-kepler: ## Force kill all running kepler processes
	@echo "Force killing all kepler processes..."
	@echo "Attempting multiple kill methods..."
	@pkill -9 -f kepler 2>/dev/null || true
	@killall -9 kepler 2>/dev/null || true
	@ps aux | grep -i kepler | grep -v grep | awk '{print $$2}' | while read pid; do \
		if [ -n "$$pid" ] && [ "$$pid" != "$$" ]; then \
			echo "  Killing PID $$pid..."; \
			kill -9 $$pid 2>/dev/null || true; \
			kill -KILL $$pid 2>/dev/null || true; \
			kill -TERM $$pid 2>/dev/null || true; \
			PARENT_PID=$$(ps -p $$pid -o ppid= 2>/dev/null | tr -d ' '); \
			if [ -n "$$PARENT_PID" ] && [ "$$PARENT_PID" != "1" ] && [ "$$PARENT_PID" != "$$" ]; then \
				echo "    Also killing parent PID $$PARENT_PID..."; \
				kill -9 $$PARENT_PID 2>/dev/null || true; \
			fi; \
		fi; \
	done || true
	@echo "Waiting 2 seconds for processes to die..."
	@sleep 2
	@ps aux | grep -i kepler | grep -v grep | awk '{print $$2}' | while read pid; do \
		if [ -n "$$pid" ] && [ "$$pid" != "$$" ]; then \
			echo "  Force killing stuck PID $$pid (may be in uninterruptible sleep)..."; \
			kill -9 $$pid 2>/dev/null || true; \
			kill -KILL $$pid 2>/dev/null || true; \
			kill -TERM $$pid 2>/dev/null || true; \
			PARENT_PID=$$(ps -p $$pid -o ppid= 2>/dev/null | tr -d ' '); \
			if [ -n "$$PARENT_PID" ] && [ "$$PARENT_PID" != "1" ] && [ "$$PARENT_PID" != "$$" ]; then \
				echo "    Killing parent PID $$PARENT_PID..."; \
				kill -9 $$PARENT_PID 2>/dev/null || true; \
			fi; \
			if ps -p $$pid >/dev/null 2>&1; then \
				echo "    ⚠ PID $$pid still exists (in uninterruptible sleep - cannot be killed)"; \
			else \
				echo "    ✓ PID $$pid killed"; \
			fi; \
		fi; \
	done || true
	@echo ""
	@echo "Checking for remaining processes..."
	@REMAINING=$$(ps aux | grep -i kepler | grep -v grep | wc -l | tr -d ' '); \
	if [ "$$REMAINING" -gt 0 ]; then \
		echo "⚠ Warning: $$REMAINING kepler process(es) still running (in uninterruptible sleep):"; \
		ps aux | grep -i kepler | grep -v grep | awk '{printf "  PID %-6s State: %-2s Command: %s %s %s\n", $$2, $$8, $$11, $$12, $$13}'; \
		echo ""; \
		echo "  These processes are in uninterruptible sleep (UE state) and CANNOT be killed"; \
		echo "  They are waiting on a kernel operation that cannot be interrupted"; \
		echo ""; \
		echo "  Diagnostic commands (run manually):"; \
		ps aux | grep -i kepler | grep -v grep | awk '{print $$2}' | head -1 | while read pid; do \
			if [ -n "$$pid" ]; then \
				echo "    lsof -p $$pid | head -20"; \
				echo "    ps -p $$pid -o pid,ppid,state,command"; \
			fi; \
		done; \
		echo ""; \
		echo "  Options:"; \
		echo "    1. Wait - they may complete the I/O operation and exit"; \
		echo "    2. Restart your computer (only way to force kill UE processes)"; \
		echo "    3. Check for hung file systems: mount | grep -E '(nfs|smb|cifs)'"; \
		echo "    4. These are likely zombie processes from previous failed operations"; \
	else \
		echo "✓ All kepler processes killed"; \
	fi

kill-cargo: ## Force kill all stuck cargo processes
	@echo "Force killing all cargo processes..."
	@pkill -9 -f 'cargo.*build' 2>/dev/null || true
	@pkill -9 -f 'cargo.*test' 2>/dev/null || true
	@pkill -9 -f 'cargo.*check' 2>/dev/null || true
	@pkill -9 -f 'rustc' 2>/dev/null || true
	@ps aux | grep -E 'cargo|rustc' | grep -v grep | awk '{print $$2}' | xargs kill -9 2>/dev/null || true
	@echo "✓ All cargo processes killed"

kill-npm: ## Force kill all stuck npm/node processes
	@echo "Force killing all npm/node processes..."
	@pkill -9 -f 'npm.*dev' 2>/dev/null || true
	@pkill -9 -f 'vite' 2>/dev/null || true
	@pkill -9 -f 'node.*kepler' 2>/dev/null || true
	@ps aux | grep -E 'npm|node|vite' | grep -i kepler | grep -v grep | awk '{print $$2}' | xargs kill -9 2>/dev/null || true
	@echo "✓ All npm/node processes killed"

list-processes: ## List all running kepler, cargo, and npm processes
	@echo "=== Kepler Processes ==="
	@ps aux | grep -i kepler | grep -v grep || echo "  No kepler processes found"
	@echo ""
	@echo "=== Cargo Processes ==="
	@ps aux | grep -E 'cargo|rustc' | grep -v grep || echo "  No cargo processes found"
	@echo ""
	@echo "=== NPM/Node Processes ==="
	@ps aux | grep -E 'npm|node|vite' | grep -i kepler | grep -v grep || echo "  No npm/node processes found"
	@echo ""
	@echo "=== PID Files ==="
	@find . -name "*.pid" -o -name ".kepler-*.pid" 2>/dev/null | head -10 || echo "  No PID files found"

clean-pids: ## Clean up all PID files
	@echo "Cleaning up PID files..."
	@find . -name "*.pid" -delete 2>/dev/null || true
	@find . -name ".kepler-*.pid" -delete 2>/dev/null || true
	@rm -f .kepler-watch.pid 2>/dev/null || true
	@echo "✓ PID files cleaned"

# Convenience aliases
all: build ## Alias for build
