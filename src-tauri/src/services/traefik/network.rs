// Network configuration for Traefik
use anyhow::Result;
use colored::*;
use crate::config::Config;
use crate::utils::SshClient;
use crate::services::unraid::ContainerManager;
use crate::services::network::DockerNetworkManager;

/// Check if server is Unraid
pub async fn check_is_unraid(ssh: &SshClient) -> Result<bool> {
    let unraid_check = "test -f /etc/unraid-version && echo 'yes' || echo 'no'";
    let check_output = ssh.execute(unraid_check)?;
    Ok(String::from_utf8_lossy(&check_output.stdout).trim() == "yes")
}

/// Setup network for Traefik (macvlan for non-Unraid, bridge for Unraid)
pub async fn setup_network(
    config: &Config,
    _traefik_server: &str,
    is_unraid: bool,
    ssh: &SshClient,
    container_manager: &ContainerManager,
    traefik_ip: &str,
    network_interface: &str,
    traefik_subnet: &str,
    server_ip: &str,
) -> Result<()> {
    if is_unraid {
        println!("{}", "  ⚠ Detected Unraid server - using bridge networking with port mapping".yellow());
        println!("{}", "  Unraid uses host networking, so macvlan is not available".yellow());
        println!("{}", format!("  Traefik will use ports on {}: 18080 (HTTP), 18443 (HTTPS), and 18081 (API)", server_ip).yellow());
        println!("{}", "  Using alternative ports to avoid conflicts with Unraid web interface (80/443)".yellow());
        println!("{}", format!("  AdGuard DNS will point traefik.{} to the server IP ({})", config.base_domain, server_ip).yellow());
        println!("{}", format!("  Access: http://{}:18080, https://{}:18443, Dashboard: http://{}:18081", server_ip, server_ip, server_ip).yellow());
        println!("{}", format!("  For standard port access, configure port forwarding: {}:443 → {}:18443", server_ip, server_ip).yellow());
        
        // Create a simple bridge network for Unraid using ContainerManager
        container_manager.create_network("traefik_network").await?;
        println!("{}", "  ✓ Bridge network created/verified".green());
    } else {
        println!("{}", format!("  Traefik will use IP: {} (separate from host)", traefik_ip).cyan());
        println!("{}", format!("  Network interface: {}", network_interface).cyan());
        println!("{}", format!("  Subnet: {}", traefik_subnet).cyan());

        // Create Docker network (macvlan for non-Unraid)
        DockerNetworkManager::create_macvlan_network(
            ssh,
            "traefik_network",
            traefik_subnet,
            network_interface,
        ).await?;
    }
    
    Ok(())
}

