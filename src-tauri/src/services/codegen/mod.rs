// Code generation module for GraphQL schema to TypeScript/Rust
pub mod graphql_rust;
pub mod naming;
pub mod openapi;
pub mod rust;
pub mod types;
pub mod typescript;

use crate::config::Config;
use crate::services::unraid::graphql::schema::GraphQLSchema;
use crate::services::unraid::UnraidService;
use anyhow::{Context, Result};
use colored::*;
use serde_json::Value;
use std::fs;
use std::path::PathBuf;

/// Main code generation service
pub struct CodegenService;

impl CodegenService {
    /// Generate all types and clients (TypeScript and Rust) from the Unraid GraphQL schema
    pub async fn generate_all(
        config: &Config,
        server_name: &str,
        output_path: Option<PathBuf>,
    ) -> Result<()> {
        println!("{}", "=== Generating Types and Clients ===".green());
        println!();

        // Introspect the schema
        println!(
            "{}",
            format!("Introspecting GraphQL schema for {}...", server_name).yellow()
        );
        let schema_json = UnraidService::introspect(config, server_name)
            .await
            .context("Failed to introspect GraphQL schema")?;

        // Parse the schema
        let schema = GraphQLSchema::from_introspection(&schema_json)
            .context("Failed to parse GraphQL schema")?;

        println!(
            "{}",
            format!("  Found {} queries", schema.queries.len()).cyan()
        );
        println!(
            "{}",
            format!("  Found {} mutations", schema.mutations.len()).cyan()
        );
        println!();

        // Generate the TypeScript types, enums, functions, Rust code, and Tauri commands
        let (types_code, enums_code, functions_code, rust_code, tauri_commands_code) =
            Self::generate_code(&schema, &schema_json)?;

        // Determine output directories
        let project_root = crate::config::find_project_root_fallback()?;
        let ts_gen_dir = if let Some(path) = output_path {
            // If output path is provided, use its parent directory
            path.parent()
                .unwrap_or(&project_root.join("src").join("lib").join("gen"))
                .to_path_buf()
        } else {
            // Default to src/lib/gen
            project_root.join("src").join("lib").join("gen")
        };

        let rust_gen_dir = project_root
            .join("src-tauri")
            .join("src")
            .join("services")
            .join("unraid")
            .join("gen");

        // TypeScript files
        let types_path = ts_gen_dir.join("types.d.ts");
        let enums_path = ts_gen_dir.join("enums.ts");
        let functions_path = ts_gen_dir.join("functions.ts");

        // Rust files
        let rust_path = rust_gen_dir.join("generated.rs");
        let tauri_commands_path = rust_gen_dir.join("tauri_commands.rs");

        // Create the gen directories
        fs::create_dir_all(&ts_gen_dir).context("Failed to create TypeScript gen directory")?;
        fs::create_dir_all(&rust_gen_dir).context("Failed to create Rust gen directory")?;

        // Write TypeScript types file (.d.ts)
        println!(
            "{}",
            format!("Writing types to {}...", types_path.display()).yellow()
        );
        fs::write(&types_path, types_code)
            .context(format!("Failed to write types to {}", types_path.display()))?;
        println!(
            "{}",
            format!("✓ Generated types at {}", types_path.display()).green()
        );

        // Write TypeScript enums file
        println!(
            "{}",
            format!("Writing enums to {}...", enums_path.display()).yellow()
        );
        fs::write(&enums_path, enums_code)
            .context(format!("Failed to write enums to {}", enums_path.display()))?;
        println!(
            "{}",
            format!("✓ Generated enums at {}", enums_path.display()).green()
        );

        // Write functions file
        println!(
            "{}",
            format!("Writing functions to {}...", functions_path.display()).yellow()
        );
        fs::write(&functions_path, functions_code).context(format!(
            "Failed to write functions to {}",
            functions_path.display()
        ))?;
        println!(
            "{}",
            format!("✓ Generated functions at {}", functions_path.display()).green()
        );

        // Write Rust code
        println!(
            "{}",
            format!("Writing Rust code to {}...", rust_path.display()).yellow()
        );
        fs::write(&rust_path, rust_code).context(format!(
            "Failed to write Rust code to {}",
            rust_path.display()
        ))?;
        println!(
            "{}",
            format!("✓ Generated Rust code at {}", rust_path.display()).green()
        );

        // Write Tauri commands
        println!(
            "{}",
            format!(
                "Writing Tauri commands to {}...",
                tauri_commands_path.display()
            )
            .yellow()
        );
        fs::write(&tauri_commands_path, tauri_commands_code).context(format!(
            "Failed to write Tauri commands to {}",
            tauri_commands_path.display()
        ))?;
        println!(
            "{}",
            format!(
                "✓ Generated Tauri commands at {}",
                tauri_commands_path.display()
            )
            .green()
        );

        println!();
        println!("{}", "✓ Generation complete!".green());
        println!(
            "{}",
            format!("  TypeScript: {}", ts_gen_dir.display()).cyan()
        );
        println!("{}", format!("  Rust: {}", rust_gen_dir.display()).cyan());

        Ok(())
    }

    /// Generate code for TypeScript and Rust
    /// Returns (types_code, enums_code, functions_code, rust_code, tauri_commands_code)
    pub fn generate_code(
        schema: &GraphQLSchema,
        introspection: &Value,
    ) -> Result<(String, String, String, String, String)> {
        let types_map = types::extract_all_types(introspection)?;

        let (types_code, enums_code, functions_code) =
            typescript::generate_typescript_code(schema, &types_map)?;
        let (rust_code, tauri_commands_code) = rust::generate_rust_code(schema, &types_map)?;

        Ok((
            types_code,
            enums_code,
            functions_code,
            rust_code,
            tauri_commands_code,
        ))
    }
}
