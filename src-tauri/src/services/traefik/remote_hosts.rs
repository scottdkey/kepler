// Remote Docker hosts configuration
use anyhow::Result;
use colored::*;
use crate::config::Config;
use crate::utils::SshClient;
use crate::services::network::try_resolve_dns;
use std::path::PathBuf;
use serde_yaml::Value;

/// Configure remote Docker hosts for Traefik
pub async fn configure_remote_docker_hosts(config: &Config, traefik_server: &str) -> Result<Vec<(String, String)>> {
    let mut endpoints = Vec::new();
    for server in &config.servers {
        if server != traefik_server {
            let server_ip = if let Some(local_ip) = config.get_local_ip(server) {
                local_ip
            } else if let Some(tailscale_ip) = config.get_tailscale_ip(server) {
                tailscale_ip
            } else {
                let fqdn = config.get_fqdn(server);
                if let Ok(Some(ip)) = try_resolve_dns(&fqdn).await {
                    ip
                } else {
                    println!("{}", format!("  ⚠ Could not determine IP for remote Docker host: {}", server).yellow());
                    continue;
                }
            };
            let endpoint = format!("tcp://{}:2375", server_ip);
            endpoints.push((server.clone(), endpoint.clone()));
            println!("{}", format!("  ✓ Configured remote Docker host: {} → {}", server, endpoint).green());
        }
    }
    Ok(endpoints)
}

/// Update compose file with remote Docker host configurations
pub async fn update_compose_with_remote_hosts(
    ssh: &SshClient,
    compose_file: &PathBuf,
    remote_hosts: &[(String, String)],
) -> Result<()> {
    println!("{}", "  Configuring Traefik for remote Docker hosts...".yellow());
    
    // Determine if this is a local or remote file path
    let compose_content = if compose_file.starts_with("/tmp/") || !compose_file.exists() {
        // Remote file path - read via SSH
        let read_cmd = format!("cat {}", compose_file.display());
        let output = ssh.execute(&read_cmd)?;
        if !output.status.success() {
            anyhow::bail!("Failed to read compose file from remote server: {}", 
                String::from_utf8_lossy(&output.stderr));
        }
        String::from_utf8_lossy(&output.stdout).to_string()
    } else {
        // Local file path - read from filesystem
        std::fs::read_to_string(compose_file)?
    };
    
    let mut updated_compose = compose_content;
    
    for (server_name, endpoint) in remote_hosts {
        let provider_name = server_name.replace("-", "_");
        let provider_config = format!(
            "      # Docker provider - Remote host: {}\n      - --providers.docker.{}.endpoint={}\n      - --providers.docker.{}.exposedbydefault=false\n      - --providers.docker.{}.network=traefik_network\n",
            server_name, provider_name, endpoint, provider_name, provider_name
        );
        
        if let Some(pos) = updated_compose.find("--providers.docker.network=traefik_network") {
            let insert_pos = updated_compose[..pos].rfind('\n').unwrap_or(0) + 1;
            updated_compose.insert_str(insert_pos, &provider_config);
        }
    }
    
    let write_cmd = format!("cat > /tmp/traefik-compose.yaml << 'EOFYAML'\n{}\nEOFYAML", updated_compose);
    ssh.execute_success(&write_cmd)?;
    Ok(())
}

/// Update compose YAML Value with remote Docker host configurations
/// Modifies YAML in place - does NOT write files to server
pub fn update_compose_yaml_with_remote_hosts(
    compose: &mut Value,
    remote_hosts: &[(String, String)],
) -> Result<()> {
    println!("{}", "  Configuring Traefik for remote Docker hosts...".yellow());
    
    // Find the traefik service and update its command
    if let Some(services) = compose.get_mut("services").and_then(|s| s.as_mapping_mut()) {
        for (_service_name, service_config) in services {
            if let Some(service_map) = service_config.as_mapping_mut() {
                // Get the command section
                if let Some(command) = service_map.get_mut("command") {
                    match command {
                        Value::Sequence(cmd_list) => {
                            // Find where to insert new provider configs
                            // Look for the last docker provider config
                            let mut insert_pos = cmd_list.len();
                            for (i, cmd_item) in cmd_list.iter().enumerate().rev() {
                                if let Some(cmd_str) = cmd_item.as_str() {
                                    if cmd_str.contains("--providers.docker.network=traefik_network") {
                                        insert_pos = i + 1;
                                        break;
                                    }
                                }
                            }
                            
                            // Add remote host provider configs
                            for (server_name, endpoint) in remote_hosts {
                                let provider_name = server_name.replace("-", "_");
                                cmd_list.insert(insert_pos, Value::String(format!("--providers.docker.{}.endpoint={}", provider_name, endpoint)));
                                insert_pos += 1;
                                cmd_list.insert(insert_pos, Value::String(format!("--providers.docker.{}.exposedbydefault=false", provider_name)));
                                insert_pos += 1;
                                cmd_list.insert(insert_pos, Value::String(format!("--providers.docker.{}.network=traefik_network", provider_name)));
                                insert_pos += 1;
                            }
                        }
                        _ => {
                            // Command is not a sequence, can't modify easily
                            println!("{}", "  ⚠ Command format not supported for remote hosts".yellow());
                        }
                    }
                }
            }
        }
    }
    
    Ok(())
}

