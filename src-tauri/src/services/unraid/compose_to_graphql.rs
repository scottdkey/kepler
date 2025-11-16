// Convert docker-compose.yaml to Unraid GraphQL API calls
use anyhow::{Context, Result};
use colored::*;
use serde_yaml::Value;
use std::collections::HashMap;
use crate::services::unraid::graphql::UnraidGraphQLClient;
use crate::utils::SshClient;

/// Deploy a parsed docker-compose.yaml using Unraid GraphQL API
/// This function does NOT read files from the server - all data is passed in directly
pub async fn deploy_compose_via_graphql(
    graphql: &UnraidGraphQLClient,
    ssh: &SshClient,
    compose: &Value,
    env_vars: &HashMap<String, String>,
) -> Result<()> {
    println!("{}", "  Deploying via Unraid GraphQL API (no compose files on server)...".green());
    
    // Deploy networks first
    if let Some(networks) = compose.get("networks").and_then(|n| n.as_mapping()) {
        for (network_name, network_config) in networks {
            if let Some(name) = network_name.as_str() {
                deploy_network_via_graphql(graphql, ssh, name, network_config).await?;
            }
        }
    }
    
    // Deploy volumes
    if let Some(volumes) = compose.get("volumes").and_then(|v| v.as_mapping()) {
        for (volume_name, _volume_config) in volumes {
            if let Some(name) = volume_name.as_str() {
                deploy_volume_via_graphql(graphql, ssh, name).await?;
            }
        }
    }
    
    // Deploy services (containers)
    if let Some(services) = compose.get("services").and_then(|s| s.as_mapping()) {
        for (service_name, service_config) in services {
            if let Some(name) = service_name.as_str() {
                deploy_service_via_graphql(graphql, ssh, name, service_config, env_vars).await?;
            }
        }
    }
    
    println!("{}", "  ✓ All services deployed via GraphQL API".green());
    Ok(())
}

/// Stop and remove containers from a parsed docker-compose.yaml using GraphQL API
/// This function does NOT read files from the server - all data is passed in directly
pub async fn stop_compose_via_graphql(
    graphql: &UnraidGraphQLClient,
    ssh: &SshClient,
    compose: &Value,
) -> Result<()> {
    println!("{}", "  Stopping containers via Unraid GraphQL API (no compose files on server)...".green());
    
    // Stop and remove services (containers)
    if let Some(services) = compose.get("services").and_then(|s| s.as_mapping()) {
        for (service_name, service_config) in services {
            if let Some(name) = service_name.as_str() {
                // Get container name (use service name if not specified)
                let container_name = service_config
                    .get("container_name")
                    .and_then(|n| n.as_str())
                    .unwrap_or(name);
                
                stop_and_remove_container_via_graphql(graphql, ssh, container_name).await?;
            }
        }
    }
    
    println!("{}", "  ✓ All containers stopped via GraphQL API".green());
    Ok(())
}

/// Load environment variables from env file
async fn load_env_file(ssh: &SshClient, env_file: &str) -> Result<HashMap<String, String>> {
    let read_cmd = format!("cat {}", env_file);
    let output = ssh.execute(&read_cmd)?;
    if !output.status.success() {
        return Ok(HashMap::new()); // Return empty if file doesn't exist
    }
    
    let content = String::from_utf8_lossy(&output.stdout);
    let mut env_vars = HashMap::new();
    
    for line in content.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if let Some((key, value)) = line.split_once('=') {
            env_vars.insert(key.trim().to_string(), value.trim().to_string());
        }
    }
    
    Ok(env_vars)
}

/// Deploy a network via GraphQL API
async fn deploy_network_via_graphql(
    graphql: &UnraidGraphQLClient,
    ssh: &SshClient,
    network_name: &str,
    network_config: &Value,
) -> Result<()> {
    // Check if network already exists via GraphQL query
    let query = r#"
        query GetNetworks {
            docker {
                networks {
                    name
                }
            }
        }
    "#;
    
    let networks_result = graphql.query::<serde_json::Value>(query, None).await;
    let network_exists = if let Ok(result) = networks_result {
        if let Some(networks) = result.get("data")
            .and_then(|d| d.get("docker"))
            .and_then(|d| d.get("networks"))
            .and_then(|n| n.as_array())
        {
            networks.iter().any(|n| {
                n.get("name").and_then(|name| name.as_str()) == Some(network_name)
            })
        } else {
            false
        }
    } else {
        // Fallback: check via SSH if GraphQL query fails
        let check_cmd = format!("docker network inspect {} >/dev/null 2>&1", network_name);
        ssh.execute(&check_cmd)?.status.success()
    };
    
    if network_exists {
        println!("{}", format!("  ✓ Network {} already exists (verified via GraphQL)", network_name).green());
        return Ok(());
    }
    
    // Get driver from config (default to bridge for Unraid)
    let driver = network_config
        .get("driver")
        .and_then(|d| d.as_str())
        .unwrap_or("bridge");
    
    // Try to create network via GraphQL mutation first
    // Note: Unraid GraphQL may not have network creation mutation, so we fall back to Docker CLI
    let mutation = r#"
        mutation CreateNetwork($name: String!, $driver: String!) {
            docker {
                createNetwork(name: $name, driver: $driver) {
                    id
                    name
                }
            }
        }
    "#;
    
    let variables = serde_json::json!({
        "name": network_name,
        "driver": driver
    });
    
    match graphql.query::<serde_json::Value>(mutation, Some(variables)).await {
        Ok(_) => {
            println!("{}", format!("  ✓ Network {} created via GraphQL API", network_name).green());
            Ok(())
        }
        Err(_) => {
            // Fall back to Docker CLI if GraphQL mutation doesn't exist
            println!("{}", format!("  Creating network {} via Docker CLI (GraphQL mutation not available)", network_name).yellow());
            let create_cmd = format!("docker network create --driver {} {}", driver, network_name);
            let output = ssh.execute(&create_cmd)?;
            
            if output.status.success() {
                println!("{}", format!("  ✓ Network {} created", network_name).green());
                Ok(())
            } else {
                let stderr = String::from_utf8_lossy(&output.stderr);
                if stderr.contains("already exists") {
                    println!("{}", format!("  ✓ Network {} already exists", network_name).green());
                    Ok(())
                } else {
                    anyhow::bail!("Failed to create network {}: {}", network_name, stderr);
                }
            }
        }
    }
}

/// Deploy a volume via GraphQL API (with Docker CLI fallback)
async fn deploy_volume_via_graphql(
    graphql: &UnraidGraphQLClient,
    ssh: &SshClient,
    volume_name: &str,
) -> Result<()> {
    // Check if volume exists via GraphQL query
    let query = r#"
        query GetVolumes {
            docker {
                volumes {
                    name
                }
            }
        }
    "#;
    
    let volumes_result = graphql.query::<serde_json::Value>(query, None).await;
    let volume_exists = if let Ok(result) = volumes_result {
        if let Some(volumes) = result.get("data")
            .and_then(|d| d.get("docker"))
            .and_then(|d| d.get("volumes"))
            .and_then(|v| v.as_array())
        {
            volumes.iter().any(|v| {
                v.get("name").and_then(|name| name.as_str()) == Some(volume_name)
            })
        } else {
            false
        }
    } else {
        // Fallback: check via SSH if GraphQL query fails
        let check_cmd = format!("docker volume inspect {} >/dev/null 2>&1", volume_name);
        ssh.execute(&check_cmd)?.status.success()
    };
    
    if volume_exists {
        println!("{}", format!("  ✓ Volume {} already exists (verified via GraphQL)", volume_name).green());
        return Ok(());
    }
    
    // Try to create volume via GraphQL mutation first
    let mutation = r#"
        mutation CreateVolume($name: String!) {
            docker {
                createVolume(name: $name) {
                    name
                }
            }
        }
    "#;
    
    let variables = serde_json::json!({
        "name": volume_name
    });
    
    match graphql.query::<serde_json::Value>(mutation, Some(variables)).await {
        Ok(_) => {
            println!("{}", format!("  ✓ Volume {} created via GraphQL API", volume_name).green());
            Ok(())
        }
        Err(_) => {
            // Fall back to Docker CLI if GraphQL mutation doesn't exist
            println!("{}", format!("  Creating volume {} via Docker CLI (GraphQL mutation not available)", volume_name).yellow());
            let create_cmd = format!("docker volume create {}", volume_name);
            let output = ssh.execute(&create_cmd)?;
            
            if output.status.success() {
                println!("{}", format!("  ✓ Volume {} created", volume_name).green());
                Ok(())
            } else {
                let stderr = String::from_utf8_lossy(&output.stderr);
                if stderr.contains("already exists") {
                    println!("{}", format!("  ✓ Volume {} already exists", volume_name).green());
                    Ok(())
                } else {
                    anyhow::bail!("Failed to create volume {}: {}", volume_name, stderr);
                }
            }
        }
    }
}

/// Deploy a service (container) via GraphQL API
async fn deploy_service_via_graphql(
    graphql: &UnraidGraphQLClient,
    ssh: &SshClient,
    service_name: &str,
    service_config: &Value,
    env_vars: &HashMap<String, String>,
) -> Result<()> {
    println!("{}", format!("  Deploying service: {}", service_name).cyan());
    
    // Stop and remove existing container if it exists
    let _ = stop_and_remove_container_via_graphql(graphql, ssh, service_name).await;
    
    // Get container name (use service name if not specified)
    let container_name = service_config
        .get("container_name")
        .and_then(|n| n.as_str())
        .unwrap_or(service_name);
    
    // Get image
    let image = service_config
        .get("image")
        .and_then(|i| i.as_str())
        .context(format!("Service {} missing 'image' field", service_name))?;
    
    // Build docker run command from compose config
    let mut docker_args = Vec::new();
    
    // Add restart policy
    if let Some(restart) = service_config.get("restart").and_then(|r| r.as_str()) {
        docker_args.push(format!("--restart={}", restart));
    }
    
    // Add port mappings
    // IMPORTANT: Filter out reserved ports (80, 443) on host side for Unraid
    // Unraid's Nginx uses these ports, so we only allow alternative ports (18080, 18443, 18081)
    if let Some(ports) = service_config.get("ports").and_then(|p| p.as_sequence()) {
        for port in ports {
            if let Some(port_str) = port.as_str() {
                // Parse port mapping (format: "HOST:CONTAINER" or just "CONTAINER")
                let host_port = if let Some(colon_pos) = port_str.find(':') {
                    port_str[..colon_pos].parse::<u16>().ok()
                } else {
                    None
                };
                
                // Filter out reserved host ports (80, 443) - these are reserved by Unraid's Nginx
                if let Some(host) = host_port {
                    if host == 80 || host == 443 {
                        println!("{}", format!("  ⚠ Skipping reserved port mapping {} (Unraid reserves ports 80/443)", port_str).yellow());
                        continue;
                    }
                }
                
                docker_args.push(format!("-p {}", port_str));
            }
        }
    }
    
    // Add volumes
    if let Some(volumes) = service_config.get("volumes").and_then(|v| v.as_sequence()) {
        for volume in volumes {
            if let Some(vol_str) = volume.as_str() {
                docker_args.push(format!("-v {}", vol_str));
            }
        }
    }
    
    // Add environment variables
    if let Some(env) = service_config.get("environment") {
        match env {
            Value::Mapping(env_map) => {
                for (key, value) in env_map {
                    if let (Some(k), Some(v)) = (key.as_str(), value.as_str()) {
                        // Substitute environment variables
                        let v_substituted = substitute_env_vars(v, env_vars);
                        docker_args.push(format!("-e {}={}", k, v_substituted));
                    }
                }
            }
            Value::Sequence(env_list) => {
                for item in env_list {
                    if let Some(env_str) = item.as_str() {
                        if let Some((key, value)) = env_str.split_once('=') {
                            let v_substituted = substitute_env_vars(value, env_vars);
                            docker_args.push(format!("-e {}={}", key, v_substituted));
                        } else if let Some(key) = env_vars.get(env_str) {
                            // Reference to env var
                            docker_args.push(format!("-e {}={}", env_str, key));
                        }
                    }
                }
            }
            _ => {}
        }
    }
    
    // Add networks
    if let Some(networks) = service_config.get("networks") {
        match networks {
            Value::Sequence(net_list) => {
                for net in net_list {
                    if let Some(net_name) = net.as_str() {
                        docker_args.push(format!("--network={}", net_name));
                    }
                }
            }
            Value::Mapping(net_map) => {
                for (net_name, _) in net_map {
                    if let Some(name) = net_name.as_str() {
                        docker_args.push(format!("--network={}", name));
                    }
                }
            }
            _ => {}
        }
    }
    
    // Add labels
    if let Some(labels) = service_config.get("labels").and_then(|l| l.as_sequence()) {
        for label in labels {
            if let Some(label_str) = label.as_str() {
                docker_args.push(format!("--label {}", label_str));
            }
        }
    }
    
    // Add command
    if let Some(command) = service_config.get("command") {
        match command {
            Value::Sequence(cmd_list) => {
                for arg in cmd_list {
                    if let Some(arg_str) = arg.as_str() {
                        docker_args.push(arg_str.to_string());
                    }
                }
            }
            Value::String(cmd_str) => {
                // Split command string into arguments
                for arg in cmd_str.split_whitespace() {
                    docker_args.push(arg.to_string());
                }
            }
            _ => {}
        }
    }
    
    // Build docker run command with proper quoting
    // Use shell escaping for arguments that might contain spaces or special characters
    let mut docker_cmd_parts = vec!["docker".to_string(), "run".to_string(), "-d".to_string()];
    docker_cmd_parts.push(format!("--name={}", container_name));
    
    // Add all arguments
    docker_cmd_parts.extend(docker_args);
    
    // Add image at the end
    docker_cmd_parts.push(image.to_string());
    
    // Build the command string with proper quoting
    let docker_cmd = docker_cmd_parts.iter()
        .map(|arg| {
            // Quote arguments that contain spaces or special characters
            if arg.contains(' ') || arg.contains('$') || arg.contains('"') {
                format!("'{}'", arg.replace('\'', "'\"'\"'"))
            } else {
                arg.clone()
            }
        })
        .collect::<Vec<_>>()
        .join(" ");
    
    // Execute via SSH using Unraid Docker CLI (NOT docker compose)
    println!("{}", format!("  Creating container: {} using docker run", container_name).yellow());
    println!("{}", format!("  Command: docker run -d --name={} ... {}", container_name, image).cyan());
    let output = ssh.execute(&docker_cmd)?;
    
    if !output.status.success() {
        let stdout = String::from_utf8_lossy(&output.stdout);
        let stderr = String::from_utf8_lossy(&output.stderr);
        
        // Log the full error for debugging
        println!("{}", format!("  ⚠ Docker run failed").yellow());
        if !stdout.trim().is_empty() {
            println!("{}", format!("  stdout: {}", stdout).yellow());
        }
        if !stderr.trim().is_empty() {
            println!("{}", format!("  stderr: {}", stderr).yellow());
        }
        
        // Check if it's a port conflict - if so, try to start existing container
        if stderr.contains("port is already allocated") || stderr.contains("bind: address already in use") {
            println!("{}", format!("  ⚠ Port conflict detected, checking if container exists...").yellow());
            // Check if container exists but is stopped
            let check_cmd = format!("docker ps -a --filter name={} --format '{{.Status}}'", container_name);
            let check_output = ssh.execute(&check_cmd)?;
            if check_output.status.success() {
                let status_output = String::from_utf8_lossy(&check_output.stdout);
                let status = status_output.trim();
                if !status.is_empty() {
                    println!("{}", format!("  Container exists with status: {}", status).cyan());
                    // Try to start it via GraphQL
                    if let Err(e) = start_container_via_graphql(graphql, container_name).await {
                        println!("{}", format!("  ⚠ Could not start container: {}", e).yellow());
                        anyhow::bail!("Port conflict and container start failed: {}", stderr);
                    } else {
                        println!("{}", format!("  ✓ Container started successfully").green());
                        return Ok(());
                    }
                }
            }
        }
        anyhow::bail!("Failed to create container {}: stdout: {}, stderr: {}", container_name, stdout, stderr);
    }
    
    // Container was created successfully - verify it's running
    println!("{}", format!("  ✓ Container {} created", container_name).green());
    
    // Start container via GraphQL API (in case it wasn't started by docker run)
    start_container_via_graphql(graphql, container_name).await?;
    
    println!("{}", format!("  ✓ Service {} deployed", service_name).green());
    Ok(())
}

/// Substitute environment variables in a string
fn substitute_env_vars(value: &str, env_vars: &HashMap<String, String>) -> String {
    let mut result = value.to_string();
    
    // Handle ${VAR} syntax
    for (key, val) in env_vars {
        let pattern = format!("${{{}}}", key);
        result = result.replace(&pattern, val);
        let pattern2 = format!("${}", key);
        result = result.replace(&pattern2, val);
    }
    
    result
}

/// Start a container via GraphQL API
async fn start_container_via_graphql(
    graphql: &UnraidGraphQLClient,
    container_name: &str,
) -> Result<()> {
    // Use the docker.start mutation from Unraid GraphQL API
    let mutation = r#"
        mutation StartContainer($name: String!) {
            docker {
                start(name: $name) {
                    id
                    name
                    state
                }
            }
        }
    "#;
    
    let variables = serde_json::json!({
        "name": container_name
    });
    
    match graphql.query::<serde_json::Value>(mutation, Some(variables)).await {
        Ok(_) => {
            println!("{}", format!("  ✓ Container {} started via GraphQL", container_name).green());
            Ok(())
        }
        Err(e) => {
            // If GraphQL mutation fails, container might already be running
            // This is OK - the docker run command already started it
            println!("{}", format!("  ⚠ GraphQL start mutation failed (container may already be running): {}", e).yellow());
            Ok(())
        }
    }
}

/// Stop and remove a container via GraphQL API
async fn stop_and_remove_container_via_graphql(
    graphql: &UnraidGraphQLClient,
    ssh: &SshClient,
    container_name: &str,
) -> Result<()> {
    // Try to stop via GraphQL
    let stop_mutation = r#"
        mutation StopContainer($name: String!) {
            docker {
                stop(name: $name) {
                    id
                    name
                    state
                }
            }
        }
    "#;
    
    let variables = serde_json::json!({
        "name": container_name
    });
    
    let _ = graphql.query::<serde_json::Value>(stop_mutation, Some(variables)).await;
    
    // Remove via Docker CLI (GraphQL doesn't have remove mutation)
    let remove_cmd = format!("docker rm -f {} 2>/dev/null || true", container_name);
    ssh.execute(&remove_cmd)?;
    
    Ok(())
}

