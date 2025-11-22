// Network configuration for Caddy
use crate::config::Config;
use crate::services::unraid::ContainerManager;
use crate::utils::SshClient;
use anyhow::{Context, Result};
use colored::*;

/// Check if server is Unraid
pub async fn check_is_unraid(ssh: &SshClient) -> Result<bool> {
    let unraid_check = "test -f /etc/unraid-version && echo 'yes' || echo 'no'";
    let check_output = ssh.execute(unraid_check)?;
    Ok(String::from_utf8_lossy(&check_output.stdout).trim() == "yes")
}

/// Setup network for Caddy (macvlan for non-Unraid, bridge for Unraid)
pub async fn setup_network(
    config: &Config,
    _caddy_server: &str,
    is_unraid: bool,
    ssh: &SshClient,
    _container_manager: &ContainerManager,
    caddy_ip: &str,
    _network_interface: &str,
    _caddy_subnet: &str,
    _server_ip: &str,
) -> Result<()> {
    if is_unraid {
        println!(
            "{}",
            "  ⚠ Detected Unraid server - using br0 network with standard ports".yellow()
        );
        println!(
            "{}",
            format!("  Caddy will use IP: {} on br0 network", caddy_ip).yellow()
        );
        println!(
            "{}",
            format!("  Ports 80 (HTTP) and 443 (HTTPS) will be exposed on the host",).yellow()
        );
        println!(
            "{}",
            format!(
                "  AdGuard DNS will point caddy.{} to {}",
                config.base_domain, caddy_ip
            )
            .yellow()
        );

        // Ensure br0 network exists
        let check_br0 = format!("docker network inspect br0 >/dev/null 2>&1 || echo 'not_found'");
        let br0_check = ssh.execute(&check_br0)?;
        let br0_output = String::from_utf8_lossy(&br0_check.stdout);
        if br0_output.contains("not_found") {
            println!("{}", "  ⚠ br0 network not found - it should exist on Unraid. Please create it manually if needed.".yellow());
        } else {
            println!("{}", "  ✓ br0 network verified".green());
        }
    } else {
        // For Debian VMs, use standard bridge network with port mapping
        println!(
            "{}",
            "  Creating standard bridge network for Caddy...".cyan()
        );

        // Create standard bridge network (not macvlan)
        // First check if network exists, if not create it
        let check_network_cmd = "docker network inspect caddy_network >/dev/null 2>&1";
        let network_exists = ssh.execute(check_network_cmd).is_ok();

        if !network_exists {
            let create_network_cmd = "docker network create caddy_network";
            ssh.execute_success(create_network_cmd)
                .context("Failed to create caddy_network")?;
        }

        println!("{}", "  ✓ Bridge network created/verified".green());

        // Configure firewall to allow ports 80, 443, 9000 (Portainer HTTP), and 9443 (Portainer HTTPS)
        println!(
            "{}",
            "  Configuring firewall for ports 80, 443, 9000, and 9443...".cyan()
        );

        // Try ufw (Ubuntu/Debian) - use sudo for UFW commands
        let ufw_cmd = r#"
            if command -v ufw >/dev/null 2>&1; then
                sudo ufw allow 80/tcp comment 'Caddy HTTP' 2>/dev/null || true
                sudo ufw allow 443/tcp comment 'Caddy HTTPS' 2>/dev/null || true
                sudo ufw allow 9000/tcp comment 'Portainer HTTP' 2>/dev/null || true
                sudo ufw allow 9443/tcp comment 'Portainer HTTPS' 2>/dev/null || true
                echo 'ufw'
            elif command -v firewall-cmd >/dev/null 2>&1; then
                sudo firewall-cmd --permanent --add-port=80/tcp 2>/dev/null || true
                sudo firewall-cmd --permanent --add-port=443/tcp 2>/dev/null || true
                sudo firewall-cmd --permanent --add-port=9000/tcp 2>/dev/null || true
                sudo firewall-cmd --permanent --add-port=9443/tcp 2>/dev/null || true
                sudo firewall-cmd --reload 2>/dev/null || true
                echo 'firewalld'
            elif command -v iptables >/dev/null 2>&1; then
                sudo iptables -I INPUT -p tcp --dport 80 -j ACCEPT 2>/dev/null || true
                sudo iptables -I INPUT -p tcp --dport 443 -j ACCEPT 2>/dev/null || true
                sudo iptables -I INPUT -p tcp --dport 9000 -j ACCEPT 2>/dev/null || true
                sudo iptables -I INPUT -p tcp --dport 9443 -j ACCEPT 2>/dev/null || true
                echo 'iptables'
            else
                echo 'none'
            fi
        "#;

        let fw_output = ssh.execute(ufw_cmd)?;
        let fw_result_str = String::from_utf8_lossy(&fw_output.stdout);
        let fw_result = fw_result_str.trim();
        if fw_result != "none" {
            println!(
                "{}",
                format!("  ✓ Firewall configured ({})", fw_result).green()
            );
        } else {
            println!(
                "{}",
                "  ⚠ No firewall detected - ensure ports 80/443 are open manually".yellow()
            );
        }
    }

    Ok(())
}
