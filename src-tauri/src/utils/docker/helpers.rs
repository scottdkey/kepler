// Shared helper utilities for Docker operations
use super::types::DockerComposeCommand;
use crate::utils::SshClient;
use anyhow::Result;
use std::path::Path;

/// Extract the directory from a file path, defaulting to "/" if not available
pub fn extract_file_dir(file: &str) -> String {
    Path::new(file)
        .parent()
        .and_then(|p| p.to_str())
        .unwrap_or("/")
        .to_string()
}

/// Build a docker compose command based on the command type
pub fn build_compose_command(
    compose_cmd: &DockerComposeCommand,
    subcommand: &str,
    file: &str,
    file_dir: &str,
    additional_args: Option<&str>,
) -> String {
    let compose_binary = match compose_cmd {
        DockerComposeCommand::Plugin => "docker compose",
        DockerComposeCommand::Standalone => "docker-compose",
    };

    let base_cmd = format!(
        "cd {} && {} -f {} {}",
        file_dir, compose_binary, file, subcommand
    );

    if let Some(args) = additional_args {
        format!("{} {}", base_cmd, args)
    } else {
        base_cmd
    }
}

/// Parse SSH command output, returning (stdout, stderr) as strings
pub fn parse_ssh_output(output: &std::process::Output) -> (String, String) {
    (
        String::from_utf8_lossy(&output.stdout).to_string(),
        String::from_utf8_lossy(&output.stderr).to_string(),
    )
}

/// Check if a docker compose version check output indicates success
pub fn is_compose_version_success(
    output: &std::process::Output,
    stderr: &str,
    stdout: &str,
) -> bool {
    let combined = format!("{} {}", stderr, stdout).to_lowercase();

    let has_error = combined.contains("unknown command")
        || combined.contains("command not found")
        || (stderr.contains("unknown command") && !stdout.contains("version"));

    let has_version_info = (stdout.contains("version")
        || stdout.contains("compose")
        || stdout.contains("Docker Compose"))
        && !has_error;

    output.status.success() && !has_error && has_version_info
}

/// Check if compose output indicates "unknown command" error
pub fn is_unknown_command_error(stderr: &str, stdout: &str) -> bool {
    let combined = format!("{} {}", stderr, stdout).to_lowercase();
    combined.contains("unknown command")
        || combined.contains("command not found")
        || (stderr.contains("unknown command") && !stdout.contains("version"))
}

/// Verify a Docker network exists and is accessible
pub async fn verify_network_exists(ssh: &SshClient, network_name: &str) -> Result<bool> {
    let inspect_cmd = format!("docker network inspect {} 2>&1", network_name);
    let output = ssh.execute(&inspect_cmd)?;
    Ok(output.status.success())
}

/// Get network list for debugging
pub async fn list_networks(ssh: &SshClient) -> Result<String> {
    let output = ssh.execute("docker network ls")?;
    Ok(String::from_utf8_lossy(&output.stdout).to_string())
}

// YAML manipulation helpers for compose files
use serde_yaml::{Mapping, Value};

/// Get or create the networks section in a compose YAML
pub fn get_or_create_networks_section(compose: &mut Value) -> &mut Mapping {
    // Check if networks section exists
    let needs_creation = compose.get("networks").is_none();

    if needs_creation {
        let networks_map = Mapping::new();
        if let Some(compose_map) = compose.as_mapping_mut() {
            compose_map.insert(
                Value::String("networks".to_string()),
                Value::Mapping(networks_map),
            );
        }
    }

    // Now we can safely get the networks section
    compose
        .get_mut("networks")
        .and_then(|n| n.as_mapping_mut())
        .expect("Failed to get or create networks section")
}

/// Get or create the services section in a compose YAML
pub fn get_or_create_services_section(compose: &mut Value) -> Option<&mut Mapping> {
    compose.get_mut("services").and_then(|s| s.as_mapping_mut())
}

/// Create an external network mapping entry
pub fn create_external_network_mapping(name: &str) -> Value {
    let mut network_map = Mapping::new();
    network_map.insert(
        Value::String("name".to_string()),
        Value::String(name.to_string()),
    );
    network_map.insert(Value::String("external".to_string()), Value::Bool(true));
    Value::Mapping(network_map)
}

/// Create a bridge network mapping entry
pub fn create_bridge_network_mapping() -> Value {
    let mut bridge_map = Mapping::new();
    bridge_map.insert(
        Value::String("driver".to_string()),
        Value::String("bridge".to_string()),
    );
    Value::Mapping(bridge_map)
}

/// Ensure a network exists in the networks section with external=true
pub fn ensure_external_network(networks: &mut Mapping, network_name: &str) {
    if let Some(net_config) = networks.get_mut(network_name) {
        if let Some(net_map) = net_config.as_mapping_mut() {
            net_map.insert(
                Value::String("name".to_string()),
                Value::String(network_name.to_string()),
            );
            net_map.insert(Value::String("external".to_string()), Value::Bool(true));
        }
    } else {
        networks.insert(
            Value::String(network_name.to_string()),
            create_external_network_mapping(network_name),
        );
    }
}
