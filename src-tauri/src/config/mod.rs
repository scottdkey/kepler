// Modular configuration system
//
// Structure:
// - types.rs: All configuration structs, enums, and types
// - loader.rs: Environment variable loading and parsing logic
// - server.rs: Server-specific configuration methods and utilities
// - mod.rs: Main Config struct implementation and public API

mod loader;
mod server;
mod types;

pub use loader::{load_env_vars, load_from_env};
pub use types::*;

use anyhow::Result;
use std::env;
use std::path::PathBuf;

impl Config {
    /// Load configuration from environment variables
    /// This is the main entry point for loading configuration
    pub fn load() -> Result<Self> {
        // Load environment variables (from .env, 1Password, or system env)
        load_env_vars()?;

        // Load configuration from environment variables
        load_from_env()
    }
}

/// Fallback method to find project root
pub(crate) fn find_project_root_fallback() -> Result<PathBuf> {
    let mut current = env::current_dir()?;

    loop {
        // Look for project root indicators (monorepo structure)
        if current.join(".env.example").exists()
            || current.join("compose-files").exists()
            || (current.join("packages").is_dir()
                && current.join("packages").join("kepler").exists())
        {
            return Ok(current);
        }

        match current.parent() {
            Some(parent) => current = parent.to_path_buf(),
            None => break,
        }
    }

    Ok(env::current_dir()?)
}
