// Code generation command handler
use super::super::args::GenCommands;
use crate::config::{Config, ServerType};
use crate::services::{
    codegen::graphql_rust::GraphQLRustGenerator, codegen::openapi_rust::RustOpenApiGenerator,
    codegen::tauri::TauriGenerator, CodegenService,
};
use crate::utils::logger::{info_msg, start_loading, success_msg};
use anyhow::{Context, Result};

pub async fn handle_gen(action: GenCommands) -> Result<()> {
    match action {
        GenCommands::Openapi {
            spec_url,
            output,
            package,
        } => {
            let config = Config::load()?;
            let project_root = config.project_root.clone();
            let output_dir = output.unwrap_or_else(|| {
                project_root
                    .join("src-tauri")
                    .join("src")
                    .join("services")
                    .join("portainer")
                    .join("generated")
            });

            info_msg(&format!("Generating OpenAPI client from {}", spec_url));
            // Download spec first
            let temp_spec = std::env::temp_dir().join("openapi-spec.json");
            let spec_content = reqwest::get(&spec_url)
                .await
                .context("Failed to download OpenAPI spec")?
                .text()
                .await
                .context("Failed to read spec content")?;
            std::fs::write(&temp_spec, spec_content).context("Failed to write temp spec file")?;

            RustOpenApiGenerator::generate_from_file(&temp_spec, &output_dir, &package)?;
            success_msg("OpenAPI client generation completed");
        }
        GenCommands::Graphql { server, output } => {
            let config = Config::load()?;
            let project_root = config.project_root.clone();
            let output_file = output.unwrap_or_else(|| {
                project_root
                    .join("src-tauri")
                    .join("src")
                    .join("services")
                    .join("unraid")
                    .join("graphql")
                    .join("generated.rs")
            });

            // Get server URL from config
            let server_config = config
                .server_configs
                .get(&server)
                .ok_or_else(|| anyhow::anyhow!("Server '{}' not found in config", server))?;

            let schema_url = if let Some(unraid) = &server_config.unraid {
                format!("{}/graphql", unraid.url)
            } else {
                anyhow::bail!("Server '{}' is not an Unraid server", server);
            };

            info_msg(&format!("Generating GraphQL client for server: {}", server));
            GraphQLRustGenerator::generate_from_introspection(&schema_url, &output_file, None)?;
            success_msg("GraphQL client generation completed");
        }
        GenCommands::Portainer { output } => {
            let config = Config::load()?;
            let project_root = config.project_root.clone();
            let output_dir = output.unwrap_or_else(|| {
                project_root
                    .join("src-tauri")
                    .join("src")
                    .join("services")
                    .join("portainer")
                    .join("generated")
            });

            // Download spec first, convert Swagger 2.0 to OpenAPI 3.0, then generate
            use std::fs;
            use std::io::Write;
            use std::process::Command;
            let temp_spec_swagger = std::env::temp_dir().join("portainer-spec-swagger2.json");
            let temp_spec_openapi = std::env::temp_dir().join("portainer-spec-openapi3.json");
            let spec_url = "https://api.swaggerhub.com/apis/portainer/portainer-ce/2.33.3";

            let spinner = start_loading(&format!(
                "Downloading Portainer API spec from {}...",
                spec_url
            ));
            let spec_content = reqwest::get(spec_url)
                .await
                .context("Failed to download Portainer API spec")?
                .text()
                .await
                .context("Failed to read spec content")?;
            spinner.stop(Some("Downloaded Portainer API spec"));

            let mut file =
                fs::File::create(&temp_spec_swagger).context("Failed to create temp spec file")?;
            file.write_all(spec_content.as_bytes())
                .context("Failed to write spec file")?;

            // Convert Swagger 2.0 to OpenAPI 3.0
            let spinner = start_loading("Converting Swagger 2.0 to OpenAPI 3.0...");

            // Check if swagger2openapi is installed
            let converter_available = Command::new("swagger2openapi")
                .arg("--version")
                .output()
                .is_ok();

            if !converter_available {
                spinner.update_message("swagger2openapi not found. Installing...");
                let install_output = Command::new("npm")
                    .arg("install")
                    .arg("-g")
                    .arg("swagger2openapi")
                    .output()
                    .context("Failed to install swagger2openapi")?;

                if !install_output.status.success() {
                    let stderr = String::from_utf8_lossy(&install_output.stderr);
                    spinner
                        .stop_with_error(&format!("Failed to install swagger2openapi: {}", stderr));
                    anyhow::bail!("Failed to install swagger2openapi: {}", stderr);
                }
                spinner.update_message("swagger2openapi installed. Converting...");
            }

            // Run conversion - swagger2openapi outputs to stdout by default, so we capture it
            let convert_output = Command::new("swagger2openapi")
                .arg(&temp_spec_swagger)
                .output()
                .context("Failed to run swagger2openapi")?;

            if !convert_output.status.success() {
                let stdout = String::from_utf8_lossy(&convert_output.stdout);
                let stderr = String::from_utf8_lossy(&convert_output.stderr);
                spinner.stop_with_error("Failed to convert Swagger 2.0 to OpenAPI 3.0");
                anyhow::bail!(
                    "Failed to convert Swagger 2.0 to OpenAPI 3.0:\nstdout: {}\nstderr: {}",
                    stdout,
                    stderr
                );
            }

            // swagger2openapi outputs to stdout, so we need to write it to the file
            let converted_content = String::from_utf8(convert_output.stdout)
                .context("Failed to read converted OpenAPI spec from stdout")?;

            // Write the converted content to the output file
            fs::write(&temp_spec_openapi, converted_content)
                .context("Failed to write converted OpenAPI spec file")?;

            // Verify the converted file exists
            if !temp_spec_openapi.exists() {
                spinner.stop_with_error("Conversion succeeded but output file not found");
                anyhow::bail!(
                    "Conversion succeeded but output file not found at: {}",
                    temp_spec_openapi.display()
                );
            }

            spinner.stop(Some("Converted to OpenAPI 3.0"));

            let spinner = start_loading("Generating Portainer OpenAPI client");
            RustOpenApiGenerator::generate_from_file(&temp_spec_openapi, &output_dir, "portainer")?;
            spinner.stop(Some("Portainer client generation completed"));
        }
        GenCommands::Cloudflare { output } => {
            let config = Config::load()?;
            let project_root = config.project_root.clone();
            let output_dir = output.unwrap_or_else(|| {
                project_root
                    .join("src-tauri")
                    .join("src")
                    .join("services")
                    .join("cloudflare")
                    .join("generated")
            });

            let spec_url =
                "https://raw.githubusercontent.com/cloudflare/api-schemas/main/openapi.json";

            // Download spec first to avoid hanging on large URL downloads
            use std::fs;
            use std::io::Write;
            let temp_spec = std::env::temp_dir().join("cloudflare-spec-openapi.json");

            let spinner =
                start_loading("Downloading Cloudflare API spec (this may take a minute)...");
            let spec_content = reqwest::get(spec_url)
                .await
                .context("Failed to download Cloudflare API spec")?
                .text()
                .await
                .context("Failed to read spec content")?;
            spinner.stop(Some("Downloaded Cloudflare API spec"));

            let mut file =
                fs::File::create(&temp_spec).context("Failed to create temp spec file")?;
            file.write_all(spec_content.as_bytes())
                .context("Failed to write spec file")?;

            let spinner = start_loading("Generating Cloudflare OpenAPI client...");
            RustOpenApiGenerator::generate_from_file(&temp_spec, &output_dir, "cloudflare")?;
            spinner.stop(Some("Cloudflare client generation completed"));
        }
        GenCommands::Tailscale { output } => {
            let config = Config::load()?;
            let project_root = config.project_root.clone();
            let output_dir = output.unwrap_or_else(|| {
                project_root
                    .join("src-tauri")
                    .join("src")
                    .join("services")
                    .join("tailscale")
                    .join("generated")
            });

            // Tailscale doesn't publish a public OpenAPI spec, but we can try common locations
            // or the user can provide a custom spec URL via environment variable
            let spec_url = std::env::var("TAILSCALE_OPENAPI_SPEC").unwrap_or_else(|_| {
                // Try common locations - these may not exist
                "https://api.tailscale.com/openapi.json".to_string()
            });

            // Download spec first
            use std::fs;
            use std::io::Write;
            let temp_spec = std::env::temp_dir().join("tailscale-spec-openapi.json");

            let spinner = start_loading(&format!(
                "Downloading Tailscale API spec from {}...",
                spec_url
            ));

            match reqwest::get(&spec_url).await {
                Ok(response) => {
                    if response.status().is_success() {
                        let spec_content = response
                            .text()
                            .await
                            .context("Failed to read spec content")?;
                        spinner.stop(Some("Downloaded Tailscale API spec"));

                        let mut file = fs::File::create(&temp_spec)
                            .context("Failed to create temp spec file")?;
                        file.write_all(spec_content.as_bytes())
                            .context("Failed to write spec file")?;

                        let spinner = start_loading("Generating Tailscale OpenAPI client...");
                        RustOpenApiGenerator::generate_from_file(
                            &temp_spec,
                            &output_dir,
                            "tailscale",
                        )?;
                        spinner.stop(Some("Tailscale client generation completed"));
                    } else {
                        spinner.stop_with_error(&format!(
                            "Failed to download Tailscale API spec: HTTP {}",
                            response.status()
                        ));
                        anyhow::bail!(
                            "Tailscale OpenAPI spec not found at {}. \
                            Please set TAILSCALE_OPENAPI_SPEC environment variable to a valid OpenAPI spec URL, \
                            or check if Tailscale publishes an OpenAPI spec.",
                            spec_url
                        );
                    }
                }
                Err(e) => {
                    spinner.stop_with_error("Failed to download Tailscale API spec");
                    anyhow::bail!(
                        "Failed to download Tailscale API spec from {}: {}. \
                        Please set TAILSCALE_OPENAPI_SPEC environment variable to a valid OpenAPI spec URL.",
                        spec_url,
                        e
                    );
                }
            }
        }
        GenCommands::Unraid { server, output } => {
            let config = Config::load()?;

            // If no server specified, find the first Unraid server
            let server_name = if let Some(server) = server {
                server
            } else {
                // Find first Unraid server from config
                let unraid_servers: Vec<&String> = config
                    .server_configs
                    .iter()
                    .filter(|(_, server_config)| {
                        matches!(server_config.server_type, ServerType::Unraid)
                            || server_config.unraid.is_some()
                    })
                    .map(|(name, _)| name)
                    .collect();

                if unraid_servers.is_empty() {
                    anyhow::bail!(
                        "No Unraid server found in kepler.yaml. Please specify a server name or add an Unraid server to your configuration."
                    );
                }

                let first_server = unraid_servers[0].clone();
                info_msg(&format!(
                    "No server specified, using first Unraid server: {}",
                    first_server
                ));
                first_server
            };

            info_msg(&format!(
                "Generating Unraid GraphQL types and clients for server: {}",
                server_name
            ));
            CodegenService::generate_all(&config, &server_name, output).await?;
            success_msg(&format!(
                "Unraid GraphQL generation completed for server: {}",
                server_name
            ));
        }
        GenCommands::Tauri { output, ts_output } => {
            let config = Config::load()?;
            info_msg("Generating Tauri commands and TypeScript SDK");
            TauriGenerator::generate(&config, output.clone(), ts_output.clone())?;
            success_msg("Tauri commands and TypeScript SDK generation completed");
        }
    }
    Ok(())
}
