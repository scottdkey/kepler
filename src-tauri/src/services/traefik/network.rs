// Network configuration for Traefik
use crate::config::Config;
use crate::services::unraid::ContainerManager;
use crate::utils::docker::create_macvlan_network;
use crate::utils::SshClient;
use anyhow::Result;
use colored::*;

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
    _container_manager: &ContainerManager,
    traefik_ip: &str,
    network_interface: &str,
    traefik_subnet: &str,
    _server_ip: &str,
) -> Result<()> {
    if is_unraid {
        println!(
            "{}",
            "  ⚠ Detected Unraid server - using br0 network with standard ports".yellow()
        );
        println!(
            "{}",
            format!("  Traefik will use IP: {} on br0 network", traefik_ip).yellow()
        );
        println!(
            "{}",
            format!("  Ports 80 (HTTP) and 443 (HTTPS) will be exposed on the host",).yellow()
        );
        println!(
            "{}",
            format!(
                "  AdGuard DNS will point traefik.{} to {}",
                config.base_domain, traefik_ip
            )
            .yellow()
        );
        println!(
            "{}",
            format!(
                "  Access: http://{}, https://{}, Dashboard: http://{}:8080",
                traefik_ip, traefik_ip, traefik_ip
            )
            .yellow()
        );

        // Ensure br0 network exists (it should already exist on Unraid)
        // We don't create it, just verify it exists
        let check_br0 = format!("docker network inspect br0 >/dev/null 2>&1 || echo 'not_found'");
        let br0_check = ssh.execute(&check_br0)?;
        let br0_output = String::from_utf8_lossy(&br0_check.stdout);
        if br0_output.contains("not_found") {
            println!("{}", "  ⚠ br0 network not found - it should exist on Unraid. Please create it manually if needed.".yellow());
        } else {
            println!("{}", "  ✓ br0 network verified".green());
        }
    } else {
        println!(
            "{}",
            format!("  Traefik will use IP: {} (separate from host)", traefik_ip).cyan()
        );
        println!(
            "{}",
            format!("  Network interface: {}", network_interface).cyan()
        );
        println!("{}", format!("  Subnet: {}", traefik_subnet).cyan());

        // Create Docker network (macvlan for non-Unraid)
        create_macvlan_network(ssh, "traefik_network", traefik_subnet, network_interface).await?;
    }

    Ok(())
}
