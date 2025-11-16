// Compose file preparation and modification
use anyhow::Result;
use colored::*;
use serde_yaml::Value;

/// Prepare compose YAML for Unraid (bridge networking with port mapping)
/// Modifies the YAML Value in place - does NOT write files to server
pub fn prepare_unraid_compose_yaml(compose: &mut Value, _traefik_ip: &str) -> Result<()> {
    println!(
        "{}",
        "  Preparing compose YAML for Unraid (bridge networking)...".yellow()
    );

    // Modify compose YAML for Unraid:
    // 1. Change network from macvlan to bridge
    // 2. Filter port mappings to only use alternative ports (18080, 18443, 18081)
    // 3. Remove ipv4_address assignment (not needed with bridge + port mapping)
    // 4. Remove macvlan-specific config

    // Update networks section
    if let Some(networks) = compose.get_mut("networks").and_then(|n| n.as_mapping_mut()) {
        for (_net_name, net_config) in networks {
            if let Some(net_map) = net_config.as_mapping_mut() {
                // Change driver to bridge
                if let Some(driver) = net_map.get_mut("driver") {
                    if let Some(driver_str) = driver.as_str() {
                        if driver_str == "macvlan" {
                            *driver = Value::String("bridge".to_string());
                        }
                    }
                }

                // Remove driver_opts (macvlan-specific)
                net_map.remove("driver_opts");

                // Remove ipam config (not needed for bridge)
                net_map.remove("ipam");
            }
        }
    }

    // Update services to filter ports and remove reserved ones
    if let Some(services) = compose.get_mut("services").and_then(|s| s.as_mapping_mut()) {
        for (_service_name, service_config) in services {
            if let Some(service_map) = service_config.as_mapping_mut() {
                // Update ports - filter out reserved ports (80, 443) on host side
                if let Some(ports) = service_map
                    .get_mut("ports")
                    .and_then(|p| p.as_sequence_mut())
                {
                    let mut filtered_ports = Vec::new();
                    let mut has_alternative_ports = false;

                    for port in ports.iter() {
                        if let Some(port_str) = port.as_str() {
                            // Parse port mapping (format: "HOST:CONTAINER")
                            if let Some(colon_pos) = port_str.find(':') {
                                if let Ok(host_port) = port_str[..colon_pos].parse::<u16>() {
                                    // Filter out reserved host ports (80, 443)
                                    if host_port == 80 || host_port == 443 {
                                        println!(
                                            "{}",
                                            format!(
                                                "  Removing reserved port mapping {} (Unraid reserves ports 80/443)",
                                                port_str
                                            )
                                            .yellow()
                                        );
                                        continue;
                                    }

                                    // Keep alternative ports
                                    if host_port == 18080
                                        || host_port == 18443
                                        || host_port == 18081
                                    {
                                        has_alternative_ports = true;
                                    }
                                }
                            }
                            filtered_ports.push(port.clone());
                        }
                    }

                    // Ensure alternative ports are present
                    if !has_alternative_ports {
                        filtered_ports.push(Value::String("18080:80".to_string()));
                        filtered_ports.push(Value::String("18443:443".to_string()));
                        filtered_ports.push(Value::String("18081:8080".to_string()));
                    }

                    *ports = filtered_ports;
                } else {
                    // No ports section - add alternative ports
                    let ports_vec = vec![
                        Value::String("18080:80".to_string()),
                        Value::String("18443:443".to_string()),
                        Value::String("18081:8080".to_string()),
                    ];
                    service_map.insert(
                        Value::String("ports".to_string()),
                        Value::Sequence(ports_vec),
                    );
                }

                // Remove networks.ipv4_address if present
                if let Some(networks) = service_map.get_mut("networks") {
                    if let Some(net_map) = networks.as_mapping_mut() {
                        for (_net_name, net_config) in net_map {
                            if let Some(net_cfg_map) = net_config.as_mapping_mut() {
                                net_cfg_map.remove("ipv4_address");
                            }
                        }
                    }
                }
            }
        }
    }

    println!(
        "{}",
        "  ✓ Compose YAML prepared for Unraid bridge networking with port mapping".green()
    );
    Ok(())
}
