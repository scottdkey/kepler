// OpenAPI/Swagger code generation module
use anyhow::{Context, Result};
use colored::*;
use std::fs;
use std::path::PathBuf;
use std::process::Command;

pub struct OpenApiGenerator;

impl OpenApiGenerator {
    /// Generate Rust client from OpenAPI/Swagger spec
    ///
    /// # Arguments
    /// * `spec_url` - URL to the OpenAPI/Swagger spec (JSON or YAML)
    /// * `output_dir` - Directory where generated code should be written
    /// * `package_name` - Name for the generated Rust package
    pub fn generate_from_url(
        spec_url: &str,
        output_dir: &PathBuf,
        package_name: &str,
    ) -> Result<()> {
        println!(
            "{}",
            format!("Generating Rust client from OpenAPI spec: {}", spec_url).cyan()
        );

        // Check if openapi-generator is installed
        let generator_available = Command::new("openapi-generator-cli")
            .arg("version")
            .output()
            .is_ok();

        if !generator_available {
            println!(
                "{}",
                "⚠ openapi-generator-cli not found. Installing...".yellow()
            );
            Self::install_generator()?;
        }

        // Create output directory
        fs::create_dir_all(output_dir).context("Failed to create output directory")?;

        // Generate Rust client using openapi-generator
        println!("{}", "  Generating Rust client...".yellow());
        let output = Command::new("openapi-generator-cli")
            .arg("generate")
            .arg("-i")
            .arg(spec_url)
            .arg("-g")
            .arg("rust")
            .arg("-o")
            .arg(output_dir)
            .arg("--package-name")
            .arg(package_name)
            .arg("--library")
            .arg("reqwest")
            .arg("--additional-properties")
            .arg("supportAsync=true,useSingleRequestParameter=true")
            .output()
            .context("Failed to run openapi-generator-cli")?;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            anyhow::bail!("OpenAPI generator failed: {}", stderr);
        }

        println!(
            "{}",
            format!("✓ Generated Rust client at {}", output_dir.display()).green()
        );
        Ok(())
    }

    /// Generate Rust client from local OpenAPI/Swagger spec file
    pub fn generate_from_file(
        spec_path: &PathBuf,
        output_dir: &PathBuf,
        package_name: &str,
    ) -> Result<()> {
        if !spec_path.exists() {
            anyhow::bail!("OpenAPI spec file not found: {}", spec_path.display());
        }

        let spec_url = format!("file://{}", spec_path.canonicalize()?.display());
        Self::generate_from_url(&spec_url, output_dir, package_name)
    }

    /// Install openapi-generator-cli (using npm)
    fn install_generator() -> Result<()> {
        println!(
            "{}",
            "  Installing openapi-generator-cli via npm...".yellow()
        );

        let output = Command::new("npm")
            .arg("install")
            .arg("-g")
            .arg("@openapitools/openapi-generator-cli")
            .output()
            .context("Failed to install openapi-generator-cli")?;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            anyhow::bail!("Failed to install openapi-generator-cli: {}", stderr);
        }

        println!("{}", "✓ openapi-generator-cli installed".green());
        Ok(())
    }
}
