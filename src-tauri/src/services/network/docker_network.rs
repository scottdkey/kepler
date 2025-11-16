use anyhow::Result;
use crate::utils::SshClient;
use colored::*;

/// Manages Docker network creation and configuration
pub struct DockerNetworkManager;

impl DockerNetworkManager {
    /// Create a macvlan network for a container with a dedicated IP
    /// This allows the container to have its own IP on the network, separate from the host
    pub async fn create_macvlan_network(
        ssh: &SshClient,
        network_name: &str,
        subnet: &str,
        interface: &str,
    ) -> Result<()> {
        println!("{}", format!("Creating {} with macvlan driver...", network_name).yellow());
        
        // Remove existing network if it exists (macvlan networks can't be modified)
        let remove_cmd = format!("docker network rm {} 2>/dev/null || true", network_name);
        ssh.execute(&remove_cmd)?;
        
        // Create macvlan network without gateway (uses parent interface gateway)
        // This avoids conflicts with existing network gateways (like AdGuard)
        let create_cmd = format!(
            "docker network create -d macvlan --subnet={} -o parent={} {} 2>/dev/null || true",
            subnet, interface, network_name
        );
        let network_output = ssh.execute(&create_cmd)?;
        
        // Check if network was created successfully
        let verify_cmd = format!("docker network inspect {} >/dev/null 2>&1", network_name);
        let verify_output = ssh.execute(&verify_cmd)?;
        
        if verify_output.status.success() {
            println!("{}", format!("  ✓ Network {} created successfully", network_name).green());
            Ok(())
        } else {
            // If creation failed, check if it's because network already exists with different config
            let inspect_cmd = format!("docker network inspect {} --format '{{{{.Driver}}}}' 2>/dev/null || echo ''", network_name);
            let inspect_output = ssh.execute(&inspect_cmd)?;
            let driver = String::from_utf8_lossy(&inspect_output.stdout).trim().to_string();
            
            if driver == "macvlan" {
                println!("{}", format!("  ⚠ Network {} already exists with macvlan driver, continuing...", network_name).yellow());
                Ok(())
            } else if !driver.is_empty() {
                println!("{}", format!("  ⚠ Network exists with different driver ({}), removing and recreating...", driver).yellow());
                ssh.execute(&remove_cmd)?;
                let retry_output = ssh.execute(&create_cmd)?;
                if retry_output.status.success() {
                    println!("{}", format!("  ✓ Network {} recreated successfully", network_name).green());
                    Ok(())
                } else {
                    let stderr = String::from_utf8_lossy(&retry_output.stderr);
                    anyhow::bail!("Failed to create {}: {}. Check that interface {} exists and subnet {} is available.", network_name, stderr, interface, subnet);
                }
            } else {
                let stderr = String::from_utf8_lossy(&network_output.stderr);
                anyhow::bail!("Failed to create {}: {}. Check that interface {} exists and subnet {} is available.", network_name, stderr, interface, subnet);
            }
        }
    }

}

