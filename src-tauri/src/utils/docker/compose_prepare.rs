// Generic Docker Compose YAML preparation utilities
use anyhow::Result;
use colored::*;
use serde_yaml::Value;

/// Prepare compose YAML for Unraid (br0 network with static IP)
/// Modifies the YAML Value in place - does NOT write files to server
///
/// # Arguments
/// * `compose` - The compose YAML Value to modify
/// * `static_ip` - The static IP address to assign on br0 network
/// * `remove_networks` - Optional list of network names to remove (e.g., ["traefik_network", "caddy_network"])
/// * `bridge_network` - Optional bridge network name to add (e.g., "caddy_bridge" for host.docker.internal access)
pub fn prepare_unraid_compose_yaml(
    compose: &mut Value,
    static_ip: &str,
    remove_networks: Option<&[&str]>,
    bridge_network: Option<&str>,
) -> Result<()> {
    if let Some(bridge) = bridge_network {
        println!(
            "{}",
            format!(
                "  Preparing compose YAML for Unraid (br0 network with IP: {} + {} bridge network)...",
                static_ip, bridge
            )
            .yellow()
        );
    } else {
        println!(
            "{}",
            format!(
                "  Preparing compose YAML for Unraid (br0 network with IP: {})...",
                static_ip
            )
            .yellow()
        );
    }

    // Modify compose YAML for Unraid:
    // 1. Ensure br0 network is used with the correct IP address
    // 2. Remove specified networks if present
    // 3. Keep standard ports (80, 443) - no filtering

    // Update networks section - remove specified networks, ensure br0 exists
    let networks = compose.get_mut("networks");
    if let Some(networks_map) = networks.and_then(|n| n.as_mapping_mut()) {
        // Remove specified networks
        if let Some(nets_to_remove) = remove_networks {
            for net_name in nets_to_remove {
                networks_map.remove(*net_name);
            }
        }

        // Ensure br0 is marked as external
        if let Some(br0_config) = networks_map.get_mut("br0") {
            if let Some(br0_map) = br0_config.as_mapping_mut() {
                br0_map.insert(
                    Value::String("name".to_string()),
                    Value::String("br0".to_string()),
                );
                br0_map.insert(Value::String("external".to_string()), Value::Bool(true));
            }
        } else {
            // br0 doesn't exist in networks section, add it
            let mut br0_map = serde_yaml::Mapping::new();
            br0_map.insert(
                Value::String("name".to_string()),
                Value::String("br0".to_string()),
            );
            br0_map.insert(Value::String("external".to_string()), Value::Bool(true));
            networks_map.insert(Value::String("br0".to_string()), Value::Mapping(br0_map));
        }

        // Add bridge network if specified (for host.docker.internal access)
        if let Some(bridge_name) = bridge_network {
            if networks_map.get(bridge_name).is_none() {
                let mut bridge_map = serde_yaml::Mapping::new();
                bridge_map.insert(
                    Value::String("driver".to_string()),
                    Value::String("bridge".to_string()),
                );
                // Preserve any existing IPAM configuration from the compose file
                networks_map.insert(
                    Value::String(bridge_name.to_string()),
                    Value::Mapping(bridge_map),
                );
            } else {
                // Bridge network exists - ensure it has driver set if missing
                if let Some(Value::Mapping(existing_bridge)) = networks_map.get_mut(bridge_name) {
                    if existing_bridge.get("driver").is_none() {
                        existing_bridge.insert(
                            Value::String("driver".to_string()),
                            Value::String("bridge".to_string()),
                        );
                    }
                }
            }
        }
    } else {
        // Networks section doesn't exist, create it with br0
        let mut networks_map = serde_yaml::Mapping::new();
        let mut br0_map = serde_yaml::Mapping::new();
        br0_map.insert(
            Value::String("name".to_string()),
            Value::String("br0".to_string()),
        );
        br0_map.insert(Value::String("external".to_string()), Value::Bool(true));
        networks_map.insert(Value::String("br0".to_string()), Value::Mapping(br0_map));

        // Add bridge network if specified
        if let Some(bridge_name) = bridge_network {
            let mut bridge_map = serde_yaml::Mapping::new();
            bridge_map.insert(
                Value::String("driver".to_string()),
                Value::String("bridge".to_string()),
            );
            networks_map.insert(
                Value::String(bridge_name.to_string()),
                Value::Mapping(bridge_map),
            );
        }

        if let Some(compose_map) = compose.as_mapping_mut() {
            compose_map.insert(
                Value::String("networks".to_string()),
                Value::Mapping(networks_map),
            );
        }
    }

    // Update services to ensure br0 network with correct IP
    if let Some(services) = compose.get_mut("services").and_then(|s| s.as_mapping_mut()) {
        for (_service_name, service_config) in services {
            if let Some(service_map) = service_config.as_mapping_mut() {
                // Update networks - ensure br0 has the correct IP, remove specified networks
                if let Some(networks) = service_map.get_mut("networks") {
                    if let Some(net_map) = networks.as_mapping_mut() {
                        // Remove specified networks
                        if let Some(nets_to_remove) = remove_networks {
                            for net_name in nets_to_remove {
                                net_map.remove(*net_name);
                            }
                        }

                        // Ensure br0 has the correct IP address
                        if let Some(br0_config) = net_map.get_mut("br0") {
                            if let Some(br0_cfg_map) = br0_config.as_mapping_mut() {
                                br0_cfg_map.insert(
                                    Value::String("ipv4_address".to_string()),
                                    Value::String(static_ip.to_string()),
                                );
                            } else {
                                // br0 exists but is not a mapping, convert it
                                *br0_config = Value::Mapping({
                                    let mut map = serde_yaml::Mapping::new();
                                    map.insert(
                                        Value::String("ipv4_address".to_string()),
                                        Value::String(static_ip.to_string()),
                                    );
                                    map
                                });
                            }
                        } else {
                            // br0 doesn't exist, add it
                            let mut br0_map = serde_yaml::Mapping::new();
                            br0_map.insert(
                                Value::String("ipv4_address".to_string()),
                                Value::String(static_ip.to_string()),
                            );
                            net_map
                                .insert(Value::String("br0".to_string()), Value::Mapping(br0_map));
                        }
                    }
                }
            }
        }
    }

    println!(
        "{}",
        format!(
            "  ✓ Compose YAML prepared for Unraid with br0 network (IP: {})",
            static_ip
        )
        .green()
    );
    Ok(())
}

/// Prepare compose YAML for non-Unraid servers (remove br0 network, use custom network)
/// Modifies the YAML Value in place - does NOT write files to server
///
/// # Arguments
/// * `compose` - The compose YAML Value to modify
/// * `custom_network` - The custom network name to use (e.g., "traefik_network", "caddy_network")
pub fn prepare_non_unraid_compose_yaml(compose: &mut Value, custom_network: &str) -> Result<()> {
    println!(
        "{}",
        format!(
            "  Preparing compose YAML for non-Unraid server ({} network, no br0)...",
            custom_network
        )
        .yellow()
    );

    // Modify compose YAML for non-Unraid:
    // 1. Remove br0 network from networks section
    // 2. Ensure custom_network exists and is external
    // 3. Remove br0 from all services, keep custom_network

    // Update networks section - remove br0, ensure custom_network exists
    if let Some(networks) = compose.get_mut("networks").and_then(|n| n.as_mapping_mut()) {
        networks.remove("br0");

        // Ensure custom_network is marked as external
        if let Some(custom_net_config) = networks.get_mut(custom_network) {
            if let Some(custom_net_map) = custom_net_config.as_mapping_mut() {
                custom_net_map.insert(
                    Value::String("name".to_string()),
                    Value::String(custom_network.to_string()),
                );
                custom_net_map.insert(Value::String("external".to_string()), Value::Bool(true));
            }
        } else {
            // Add custom_network if it doesn't exist
            let mut custom_net_map = serde_yaml::Mapping::new();
            custom_net_map.insert(
                Value::String("name".to_string()),
                Value::String(custom_network.to_string()),
            );
            custom_net_map.insert(Value::String("external".to_string()), Value::Bool(true));
            networks.insert(
                Value::String(custom_network.to_string()),
                Value::Mapping(custom_net_map),
            );
        }
    }

    // Update services to remove br0 network, keep custom_network
    if let Some(services) = compose.get_mut("services").and_then(|s| s.as_mapping_mut()) {
        for (_service_name, service_config) in services {
            if let Some(service_map) = service_config.as_mapping_mut() {
                // Update networks - remove br0, handle custom_network
                if let Some(networks) = service_map.get_mut("networks") {
                    if let Some(net_map) = networks.as_mapping_mut() {
                        // Remove br0 network
                        net_map.remove("br0");

                        // Ensure custom_network exists (as a simple empty mapping)
                        // Remove any existing custom_network entry and replace with empty mapping
                        net_map.remove(custom_network);
                        // Add custom_network as a simple empty reference (serializes to {})
                        net_map.insert(
                            Value::String(custom_network.to_string()),
                            Value::Mapping(serde_yaml::Mapping::new()),
                        );
                    } else if let Some(net_seq) = networks.as_sequence_mut() {
                        // Networks is a sequence (list format)
                        // Remove br0, ensure custom_network is present
                        net_seq.retain(|n| {
                            if let Some(net_str) = n.as_str() {
                                net_str != "br0"
                            } else {
                                true
                            }
                        });
                        // Add custom_network if not present
                        let has_custom_net = net_seq
                            .iter()
                            .any(|n| n.as_str().map(|s| s == custom_network).unwrap_or(false));
                        if !has_custom_net {
                            net_seq.push(Value::String(custom_network.to_string()));
                        }
                    }
                }
            }
        }
    }

    println!(
        "{}",
        format!(
            "  ✓ Compose YAML prepared for non-Unraid server ({} only, br0 removed)",
            custom_network
        )
        .green()
    );
    Ok(())
}
