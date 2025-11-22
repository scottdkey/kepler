// Code generation command handler
use super::super::args::GenCommands;
use crate::config::Config;
use crate::services::{
    codegen::graphql_rust::GraphQLRustGenerator, codegen::openapi::OpenApiGenerator, CodegenService,
};
use anyhow::Result;
use tracing::info;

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

            info!(target: "kepler", command = "gen openapi", spec_url = %spec_url, output = ?output_dir, "Generating OpenAPI client");
            OpenApiGenerator::generate_from_url(&spec_url, &output_dir, &package)?;
            info!(target: "kepler", command = "gen openapi", "OpenAPI client generation completed");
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

            info!(target: "kepler", command = "gen graphql", server = %server, output = ?output_file, "Generating GraphQL client");
            GraphQLRustGenerator::generate_from_introspection(&schema_url, &output_file, None)?;
            info!(target: "kepler", command = "gen graphql", "GraphQL client generation completed");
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

            let spec_url =
                "https://app.swaggerhub.com/apiproxy/spec/v1/apis/portainer/portainer-ce/2.33.4";

            info!(target: "kepler", command = "gen portainer", output = ?output_dir, "Generating Portainer OpenAPI client");
            OpenApiGenerator::generate_from_url(spec_url, &output_dir, "portainer")?;
            info!(target: "kepler", command = "gen portainer", "Portainer client generation completed");
        }
        GenCommands::Unraid { server, output } => {
            let config = Config::load()?;
            info!(target: "kepler", command = "gen unraid", server = %server, output = ?output, "Generating Unraid GraphQL types and clients");
            CodegenService::generate_all(&config, &server, output).await?;
            info!(target: "kepler", command = "gen unraid", server = %server, "Unraid GraphQL generation completed");
        }
    }
    Ok(())
}
