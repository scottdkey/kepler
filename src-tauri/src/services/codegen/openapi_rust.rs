// Rust-native OpenAPI code generation module
use crate::utils::logger::{print_success, progress_msg};
use anyhow::{Context, Result};
use openapiv3::OpenAPI;
use serde_json;
use serde_yaml;
use std::fs;
use std::path::PathBuf;

pub struct RustOpenApiGenerator;

impl RustOpenApiGenerator {
    /// Generate Rust client from OpenAPI spec using native Rust
    pub fn generate_from_file(
        spec_path: &PathBuf,
        output_dir: &PathBuf,
        package_name: &str,
    ) -> Result<()> {
        progress_msg("Parsing OpenAPI specification...");

        // Read and parse the spec file
        let spec_content = fs::read_to_string(spec_path)
            .with_context(|| format!("Failed to read spec file: {}", spec_path.display()))?;

        let openapi: OpenAPI = if spec_path.extension().and_then(|s| s.to_str()) == Some("yaml")
            || spec_path.extension().and_then(|s| s.to_str()) == Some("yml")
        {
            serde_yaml::from_str(&spec_content).context("Failed to parse YAML OpenAPI spec")?
        } else {
            serde_json::from_str(&spec_content).context("Failed to parse JSON OpenAPI spec")?
        };

        progress_msg("Generating Rust client code...");

        // Create output directory structure
        fs::create_dir_all(output_dir).context("Failed to create output directory")?;
        let src_dir = output_dir.join("src");
        fs::create_dir_all(&src_dir)?;
        let apis_dir = src_dir.join("apis");
        fs::create_dir_all(&apis_dir)?;
        let models_dir = src_dir.join("models");
        fs::create_dir_all(&models_dir)?;

        // Generate Cargo.toml
        Self::generate_cargo_toml(output_dir, package_name)?;

        // Generate lib.rs
        Self::generate_lib_rs(&src_dir, package_name)?;

        // Generate models
        Self::generate_models(&models_dir, &openapi)?;

        // Generate API clients
        Self::generate_apis(&apis_dir, &openapi, package_name)?;

        // Generate mod.rs for models
        Self::generate_models_mod(&models_dir)?;

        // Generate mod.rs for apis
        Self::generate_apis_mod(&apis_dir)?;

        print_success(&format!(
            "Generated Rust client at {}",
            output_dir.display()
        ));
        Ok(())
    }

    fn generate_cargo_toml(output_dir: &PathBuf, package_name: &str) -> Result<()> {
        let cargo_toml = format!(
            r#"[package]
name = "{}"
version = "1.0.0"
edition = "2021"

[dependencies]
serde = {{ version = "1.0", features = ["derive"] }}
serde_json = "1.0"
reqwest = {{ version = "0.11", default-features = false, features = ["json", "multipart"] }}
url = "2.5"
"#,
            package_name
        );

        fs::write(output_dir.join("Cargo.toml"), cargo_toml)
            .context("Failed to write Cargo.toml")?;
        Ok(())
    }

    fn generate_lib_rs(src_dir: &PathBuf, _package_name: &str) -> Result<()> {
        let lib_rs = r#"pub mod apis;
pub mod models;
"#;

        fs::write(src_dir.join("lib.rs"), lib_rs).context("Failed to write lib.rs")?;
        Ok(())
    }

    fn generate_models(models_dir: &PathBuf, _openapi: &OpenAPI) -> Result<()> {
        // For now, generate a placeholder
        // TODO: Parse schemas from openapi.components and generate Rust structs
        let placeholder = r#"// Auto-generated models
// TODO: Implement model generation from OpenAPI schemas
"#;

        fs::write(models_dir.join("mod.rs"), placeholder)
            .context("Failed to write models/mod.rs")?;
        Ok(())
    }

    fn generate_apis(apis_dir: &PathBuf, openapi: &OpenAPI, _package_name: &str) -> Result<()> {
        // Generate API client modules from paths
        // Paths is a BTreeMap, so we can iterate over it
        for (path, path_item_ref) in openapi.paths.iter() {
            // Resolve the PathItem if it's a reference
            let path_item = match path_item_ref {
                openapiv3::ReferenceOr::Item(item) => item,
                openapiv3::ReferenceOr::Reference { .. } => {
                    // Skip references for now - would need to resolve them
                    continue;
                }
            };

            let module_name = Self::path_to_module_name(path);
            let api_code = Self::generate_api_module(path, path_item);
            // File name should match the sanitized module name
            let file_name = Self::sanitize_module_name(&module_name);
            fs::write(apis_dir.join(format!("{}.rs", file_name)), api_code)
                .context("Failed to write API module")?;
        }

        Ok(())
    }

    fn generate_api_module(path: &str, path_item: &openapiv3::PathItem) -> String {
        let mut code = format!("// API module for path: {}\n\n", path);
        code.push_str("use crate::models::*;\n");
        code.push_str("use reqwest::Client;\n");
        code.push_str("use serde_json::Value;\n\n");

        // Generate methods for each operation
        if let Some(get) = &path_item.get {
            code.push_str(&Self::generate_operation_method("get", path, get));
        }
        if let Some(post) = &path_item.post {
            code.push_str(&Self::generate_operation_method("post", path, post));
        }
        if let Some(put) = &path_item.put {
            code.push_str(&Self::generate_operation_method("put", path, put));
        }
        if let Some(delete) = &path_item.delete {
            code.push_str(&Self::generate_operation_method("delete", path, delete));
        }
        if let Some(patch) = &path_item.patch {
            code.push_str(&Self::generate_operation_method("patch", path, patch));
        }

        code
    }

    fn generate_operation_method(
        method: &str,
        path: &str,
        operation: &openapiv3::Operation,
    ) -> String {
        let operation_id = operation
            .operation_id
            .as_ref()
            .map(|s| s.clone())
            .unwrap_or_else(|| format!("{}_{}", method, Self::path_to_module_name(path)));

        // Sanitize function name: convert hyphens to underscores (Rust identifiers can't have hyphens)
        let sanitized_id = operation_id.replace('-', "_");

        format!(
            r#"pub async fn {}(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {{
    let url = format!("{{}}{{}}", base_url, "{}");
    client.{}(&url).send().await?.json().await
}}

"#,
            sanitized_id, path, method
        )
    }

    fn path_to_module_name(path: &str) -> String {
        path.trim_start_matches('/')
            .replace('/', "_")
            .replace('{', "")
            .replace('}', "")
            .replace('-', "_")
            .replace('@', "_at_")
            .replace('.', "_")
            .replace(':', "_")
            .replace('!', "_")
            .replace('?', "_")
            .replace('&', "_")
            .replace('=', "_")
            .replace('+', "_")
            .replace('*', "_")
            .replace('#', "_")
            .replace('%', "_")
            .replace('$', "_")
            .replace('^', "_")
            .replace('(', "_")
            .replace(')', "_")
            .replace('[', "_")
            .replace(']', "_")
            .replace('{', "_")
            .replace('}', "_")
            .replace('|', "_")
            .replace('\\', "_")
            .replace('"', "_")
            .replace('\'', "_")
            .replace('<', "_")
            .replace('>', "_")
            .replace(',', "_")
            .replace(';', "_")
            .to_lowercase()
    }

    fn generate_models_mod(models_dir: &PathBuf) -> Result<()> {
        let mod_rs = r#"// Models module
// TODO: Add model exports here as they are generated
"#;
        fs::write(models_dir.join("mod.rs"), mod_rs).context("Failed to write models/mod.rs")?;
        Ok(())
    }

    fn generate_apis_mod(apis_dir: &PathBuf) -> Result<()> {
        // Find all .rs files in apis_dir and generate mod declarations
        let mut mods = Vec::new();
        for entry in fs::read_dir(apis_dir)? {
            let entry = entry?;
            if let Some(name) = entry.file_name().to_str() {
                if name.ends_with(".rs") && name != "mod.rs" {
                    let mod_name = name.trim_end_matches(".rs");
                    // Sanitize module name to handle special characters
                    let sanitized = Self::sanitize_module_name(mod_name);
                    mods.push((mod_name.to_string(), sanitized));
                }
            }
        }

        let mut mod_rs = String::from("// API modules\n\n");
        for (_file_name, mod_name) in &mods {
            // Use the sanitized name for the mod declaration
            mod_rs.push_str(&format!("pub mod {};\n", mod_name));
        }

        fs::write(apis_dir.join("mod.rs"), mod_rs).context("Failed to write apis/mod.rs")?;
        Ok(())
    }

    fn sanitize_module_name(name: &str) -> String {
        name.replace('@', "_at_")
            .replace('.', "_")
            .replace(':', "_")
            .replace('!', "_")
            .replace('?', "_")
            .replace('&', "_")
            .replace('=', "_")
            .replace('+', "_")
            .replace('*', "_")
            .replace('#', "_")
            .replace('%', "_")
            .replace('$', "_")
            .replace('^', "_")
            .replace('(', "_")
            .replace(')', "_")
            .replace('[', "_")
            .replace(']', "_")
            .replace('{', "_")
            .replace('}', "_")
            .replace('|', "_")
            .replace('\\', "_")
            .replace('"', "_")
            .replace('\'', "_")
            .replace('<', "_")
            .replace('>', "_")
            .replace(',', "_")
            .replace(';', "_")
    }
}
