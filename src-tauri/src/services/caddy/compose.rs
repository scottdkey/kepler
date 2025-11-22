// Compose file preparation and modification
use anyhow::{Context, Result};
use colored::*;
use serde_yaml::Value;

/// Prepare compose YAML for Debian VM (bridge network only, no br0)
pub fn prepare_debian_compose_yaml(compose: &mut Value, caddy_data_dir: &str) -> Result<()> {
    println!(
        "{}",
        "  Preparing compose YAML for Debian VM (bridge network)...".yellow()
    );

    // Update volumes to use the provided data directory
    if let Some(services) = compose.get_mut("services").and_then(|s| s.as_mapping_mut()) {
        for (_service_name, service_config) in services {
            if let Some(service_map) = service_config.as_mapping_mut() {
                // Update volumes
                if let Some(volumes) = service_map
                    .get_mut("volumes")
                    .and_then(|v| v.as_sequence_mut())
                {
                    volumes.clear();
                    volumes.push(Value::String(format!("{}/data:/data", caddy_data_dir)));
                    volumes.push(Value::String(format!("{}/config:/config", caddy_data_dir)));
                    volumes.push(Value::String(
                        "/var/run/docker.sock:/var/run/docker.sock:ro".to_string(),
                    ));
                    volumes.push(Value::String(format!(
                        "{}/Caddyfile:/etc/caddy/Caddyfile",
                        caddy_data_dir
                    )));
                }

                // Remove network_mode if present
                service_map.remove("network_mode");

                // Add port mappings for 80 and 443 (required for Debian VMs)
                println!("{}", "  Adding port mappings: 80:80, 443:443".cyan());
                let ports = service_map
                    .entry(Value::String("ports".to_string()))
                    .or_insert_with(|| Value::Sequence(serde_yaml::Sequence::new()))
                    .as_sequence_mut()
                    .context("ports is not a sequence")?;

                // Clear existing ports and add standard HTTP/HTTPS ports
                ports.clear();
                ports.push(Value::String("80:80".to_string()));
                ports.push(Value::String("443:443".to_string()));
                println!("{}", "  ✓ Port mappings configured: 80:80, 443:443".green());

                // Remove br0 network, use caddy_network bridge only
                if let Some(networks) = service_map
                    .get_mut("networks")
                    .and_then(|n| n.as_mapping_mut())
                {
                    networks.remove("br0");
                    networks.remove("caddy_bridge");
                    // Ensure caddy_network exists
                    if networks.get("caddy_network").is_none() {
                        networks.insert(
                            Value::String("caddy_network".to_string()),
                            Value::Mapping(serde_yaml::Mapping::new()),
                        );
                    }
                } else {
                    // Create networks section with caddy_network bridge only
                    let mut net_map = serde_yaml::Mapping::new();
                    net_map.insert(
                        Value::String("caddy_network".to_string()),
                        Value::Mapping(serde_yaml::Mapping::new()),
                    );
                    service_map.insert(
                        Value::String("networks".to_string()),
                        Value::Mapping(net_map),
                    );
                }

                // Ensure extra_hosts for host.docker.internal
                let extra_hosts = service_map
                    .entry(Value::String("extra_hosts".to_string()))
                    .or_insert_with(|| Value::Sequence(serde_yaml::Sequence::new()))
                    .as_sequence_mut()
                    .context("extra_hosts is not a sequence")?;

                let host_docker_internal_entry =
                    Value::String("host.docker.internal:host-gateway".to_string());
                if !extra_hosts.contains(&host_docker_internal_entry) {
                    extra_hosts.push(host_docker_internal_entry);
                }
            }
        }
    }

    // Update networks section - remove br0, use caddy_network bridge
    // Ensure networks section exists
    let networks = compose
        .as_mapping_mut()
        .and_then(|m| {
            m.entry(Value::String("networks".to_string()))
                .or_insert_with(|| Value::Mapping(serde_yaml::Mapping::new()))
                .as_mapping_mut()
        })
        .context("Failed to get or create networks section")?;

    networks.remove("br0");
    networks.remove("caddy_bridge");
    // Ensure caddy_network exists
    if networks.get("caddy_network").is_none() {
        let mut caddy_net_map = serde_yaml::Mapping::new();
        caddy_net_map.insert(
            Value::String("driver".to_string()),
            Value::String("bridge".to_string()),
        );
        networks.insert(
            Value::String("caddy_network".to_string()),
            Value::Mapping(caddy_net_map),
        );
    }

    // Remove volumes section (using bind mounts instead)
    compose.as_mapping_mut().and_then(|m| m.remove("volumes"));

    println!(
        "{}",
        format!(
            "  ✓ Compose YAML prepared for Debian VM (data: {})",
            caddy_data_dir
        )
        .green()
    );
    Ok(())
}

/// Prepare compose YAML for Unraid (br0 for static IP + bridge network for host access)
pub fn prepare_unraid_compose_yaml(compose: &mut Value, caddy_ip: &str) -> Result<()> {
    println!(
        "{}",
        "  Preparing compose YAML for Unraid (br0 + bridge network)...".yellow()
    );
    println!(
        "{}",
        format!(
            "  Using br0 for static IP ({}) and bridge network for host.docker.internal access",
            caddy_ip
        )
        .cyan()
    );

    // Ensure networks section exists with both br0 and bridge network
    let networks = compose.get_mut("networks");
    if let Some(networks_map) = networks.and_then(|n| n.as_mapping_mut()) {
        // Remove old network configs
        networks_map.remove("host_access");
        networks_map.remove("default");
        networks_map.remove("caddy_network");

        // Ensure br0 exists (external network)
        if networks_map.get("br0").is_none() {
            let mut br0_map = serde_yaml::Mapping::new();
            br0_map.insert(
                Value::String("name".to_string()),
                Value::String("br0".to_string()),
            );
            br0_map.insert(Value::String("external".to_string()), Value::Bool(true));
            networks_map.insert(Value::String("br0".to_string()), Value::Mapping(br0_map));
        }

        // Create custom bridge network for host access (only if it doesn't exist)
        if networks_map.get("caddy_bridge").is_none() {
            let mut caddy_net_map = serde_yaml::Mapping::new();
            caddy_net_map.insert(
                Value::String("driver".to_string()),
                Value::String("bridge".to_string()),
            );
            // Only add IPAM if not already configured in the compose file
            // This preserves any existing network configuration

            networks_map.insert(
                Value::String("caddy_bridge".to_string()),
                Value::Mapping(caddy_net_map),
            );
        } else {
            // Network exists - ensure it has driver set if missing, but preserve existing config
            if let Some(Value::Mapping(existing_net)) = networks_map.get_mut("caddy_bridge") {
                if existing_net.get("driver").is_none() {
                    existing_net.insert(
                        Value::String("driver".to_string()),
                        Value::String("bridge".to_string()),
                    );
                }
            }
        }
    } else {
        let mut networks_map = serde_yaml::Mapping::new();

        // Add br0 (external network)
        let mut br0_map = serde_yaml::Mapping::new();
        br0_map.insert(
            Value::String("name".to_string()),
            Value::String("br0".to_string()),
        );
        br0_map.insert(Value::String("external".to_string()), Value::Bool(true));
        networks_map.insert(Value::String("br0".to_string()), Value::Mapping(br0_map));

        // Create custom bridge network for host access (only if it doesn't exist)
        // Preserve any existing network configuration from the compose file
        let mut caddy_net_map = serde_yaml::Mapping::new();
        caddy_net_map.insert(
            Value::String("driver".to_string()),
            Value::String("bridge".to_string()),
        );
        // Only add basic driver - preserve any existing IPAM or other config from compose file

        networks_map.insert(
            Value::String("caddy_bridge".to_string()),
            Value::Mapping(caddy_net_map),
        );

        if let Some(compose_map) = compose.as_mapping_mut() {
            compose_map.insert(
                Value::String("networks".to_string()),
                Value::Mapping(networks_map),
            );
        }
    }

    // Update services to use custom bridge network
    if let Some(services) = compose.get_mut("services").and_then(|s| s.as_mapping_mut()) {
        for (_service_name, service_config) in services {
            if let Some(service_map) = service_config.as_mapping_mut() {
                // Remove network_mode if present
                service_map.remove("network_mode");

                // Ensure networks section exists with both br0 and bridge network
                let networks = service_map.get_mut("networks");
                if let Some(net_map) = networks.and_then(|n| n.as_mapping_mut()) {
                    // Remove old network configs
                    net_map.remove("host_access");
                    net_map.remove("default");
                    net_map.remove("caddy_network");

                    // Ensure br0 with static IP
                    if let Some(br0_config) = net_map.get_mut("br0") {
                        if let Some(br0_cfg_map) = br0_config.as_mapping_mut() {
                            br0_cfg_map.insert(
                                Value::String("ipv4_address".to_string()),
                                Value::String(caddy_ip.to_string()),
                            );
                        }
                    } else {
                        let mut br0_map = serde_yaml::Mapping::new();
                        br0_map.insert(
                            Value::String("ipv4_address".to_string()),
                            Value::String(caddy_ip.to_string()),
                        );
                        net_map.insert(Value::String("br0".to_string()), Value::Mapping(br0_map));
                    }

                    // Ensure caddy_bridge network for host access
                    if net_map.get("caddy_bridge").is_none() {
                        net_map.insert(
                            Value::String("caddy_bridge".to_string()),
                            Value::Mapping(serde_yaml::Mapping::new()),
                        );
                    }
                } else {
                    // Create networks section with both br0 and bridge network
                    let mut net_map = serde_yaml::Mapping::new();

                    // Add br0 with static IP
                    let mut br0_map = serde_yaml::Mapping::new();
                    br0_map.insert(
                        Value::String("ipv4_address".to_string()),
                        Value::String(caddy_ip.to_string()),
                    );
                    net_map.insert(Value::String("br0".to_string()), Value::Mapping(br0_map));

                    // Add bridge network for host access
                    net_map.insert(
                        Value::String("caddy_bridge".to_string()),
                        Value::Mapping(serde_yaml::Mapping::new()),
                    );
                    service_map.insert(
                        Value::String("networks".to_string()),
                        Value::Mapping(net_map),
                    );
                }

                // Ensure extra_hosts for host.docker.internal
                let extra_hosts = service_map
                    .entry(Value::String("extra_hosts".to_string()))
                    .or_insert_with(|| Value::Sequence(serde_yaml::Sequence::new()))
                    .as_sequence_mut()
                    .context("extra_hosts is not a sequence")?;

                let host_docker_internal_entry =
                    Value::String("host.docker.internal:host-gateway".to_string());
                if !extra_hosts.contains(&host_docker_internal_entry) {
                    extra_hosts.push(host_docker_internal_entry);
                }
            }
        }
    }

    println!(
        "{}",
        format!(
            "  ✓ Compose YAML prepared with br0 (IP: {}) + bridge network",
            caddy_ip
        )
        .green()
    );
    Ok(())
}
