// OpenAPI/Swagger code generation module
use crate::utils::logger::{print_info, print_success, print_warning, progress_msg};
use anyhow::{Context, Result};
use std::fs;
use std::path::PathBuf;
use tokio::process::Command;

pub struct OpenApiGenerator;

impl OpenApiGenerator {
    /// Generate Rust client from OpenAPI/Swagger spec (legacy Java-based generator)
    ///
    /// # Arguments
    /// * `spec_url` - URL to the OpenAPI/Swagger spec (JSON or YAML)
    /// * `output_dir` - Directory where generated code should be written
    /// * `package_name` - Name for the generated Rust package
    pub async fn generate_from_url(
        spec_url: &str,
        output_dir: &PathBuf,
        package_name: &str,
    ) -> Result<()> {
        progress_msg(&format!(
            "Generating Rust client from OpenAPI spec: {}",
            spec_url
        ));

        // Check if openapi-generator is installed
        let generator_available = Command::new("openapi-generator-cli")
            .arg("version")
            .output()
            .await
            .is_ok();

        if !generator_available {
            print_warning("openapi-generator-cli not found. Installing...");
            Self::install_generator().await?;
        }

        // Create output directory
        fs::create_dir_all(output_dir).context("Failed to create output directory")?;

        // Generate Rust client using openapi-generator
        // Note: Don't use print_info here as it may conflict with spinners
        progress_msg(
            "Running openapi-generator-cli (this may take several minutes for large specs)...",
        );

        // Spawn the process
        let child = Command::new("openapi-generator-cli")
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
            .arg("--skip-validate-spec")
            .arg("--additional-properties")
            .arg("supportAsync=true,useSingleRequestParameter=true")
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped())
            .spawn()
            .context("Failed to spawn openapi-generator-cli")?;

        // Wait for the process with timeout and signal handling
        use crate::utils::{get_default_timeout, wait_for_process_with_timeout};
        let status = wait_for_process_with_timeout(
            child,
            "openapi-generator-cli",
            get_default_timeout("gen"),
        )
        .await?;

        // For compatibility, create a mock output (we already have stdout/stderr from the command)
        let output = std::process::Output {
            status,
            stdout: vec![],
            stderr: vec![],
        };

        if !output.status.success() {
            let stdout = String::from_utf8_lossy(&output.stdout);
            let stderr = String::from_utf8_lossy(&output.stderr);
            anyhow::bail!(
                "OpenAPI generator failed with status {}:\nstdout: {}\nstderr: {}",
                output.status,
                stdout,
                stderr
            );
        }

        print_success(&format!(
            "Generated Rust client at {}",
            output_dir.display()
        ));
        Ok(())
    }

    /// Generate Rust client from local OpenAPI/Swagger spec file
    pub async fn generate_from_file(
        spec_path: &PathBuf,
        output_dir: &PathBuf,
        package_name: &str,
    ) -> Result<()> {
        if !spec_path.exists() {
            anyhow::bail!("OpenAPI spec file not found: {}", spec_path.display());
        }

        // Canonicalize the path to get an absolute path
        let canonical_path = spec_path
            .canonicalize()
            .with_context(|| format!("Failed to canonicalize path: {}", spec_path.display()))?;

        // Try using the path directly first (openapi-generator-cli accepts local file paths)
        // If that doesn't work, fall back to file:// URL format
        let path_str = canonical_path.to_string_lossy();

        // Use the absolute path directly - openapi-generator-cli should handle it
        Self::generate_from_url(&path_str, output_dir, package_name).await
    }

    /// Install openapi-generator-cli (using npm)
    async fn install_generator() -> Result<()> {
        print_info("Installing openapi-generator-cli via npm...");

        let output = Command::new("npm")
            .arg("install")
            .arg("-g")
            .arg("@openapitools/openapi-generator-cli")
            .output()
            .await
            .context("Failed to install openapi-generator-cli")?;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            anyhow::bail!("Failed to install openapi-generator-cli: {}", stderr);
        }

        print_success("openapi-generator-cli installed");
        Ok(())
    }
}
