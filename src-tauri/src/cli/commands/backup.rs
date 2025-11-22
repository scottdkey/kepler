// Backup and restore command handlers
use crate::config::Config;
use crate::utils::prepare_server_deployment;
use anyhow::Result;
use chrono::Utc;
use colored::*;
use tracing::info;

pub async fn handle_backup(service: String, server: String) -> Result<()> {
    let config = Config::load()?;
    info!(target: "kepler", command = "backup", service = %service, server = %server, "Starting backup");

    match service.as_str() {
        "portainer" => {
            let backup_dir = config.backup_dir.as_deref().unwrap_or("/opt/backups");
            let ctx = prepare_server_deployment(&config, &server).await?;
            let ssh = &ctx.ssh;

            // Create backup filename with timestamp
            let timestamp = Utc::now().format("%Y%m%d_%H%M%S");
            let backup_file = format!("portainer_backup_{}.tar.gz", timestamp);
            let backup_path = format!("{}/{}", backup_dir, backup_file);

            // Stop Portainer to ensure consistent backup
            println!("{}", "  Stopping Portainer...".cyan());
            let stop_cmd = "cd /opt/portainer && docker compose stop portainer 2>/dev/null || docker stop portainer 2>/dev/null || true";
            ssh.execute_success(stop_cmd)?;

            // Create backup from volume
            println!("{}", "  Creating backup...".cyan());
            let backup_cmd = format!(
                "docker run --rm -v portainer_portainer_data:/data -v {}:/backup alpine tar czf /backup/{} -C /data .",
                backup_dir, backup_file
            );
            ssh.execute_success(&backup_cmd)?;

            // Start Portainer again
            println!("{}", "  Starting Portainer...".cyan());
            let start_cmd = "cd /opt/portainer && docker compose up -d 2>/dev/null || docker start portainer 2>/dev/null || true";
            ssh.execute_success(start_cmd)?;

            println!("{}", format!("  ✓ Backup created: {}", backup_path).green());
            info!(target: "kepler", command = "backup", service = %service, server = %server, backup_file = %backup_path, "Backup completed");
        }
        _ => {
            anyhow::bail!(
                "Unknown service: {}. Supported services: portainer",
                service
            );
        }
    }
    Ok(())
}

pub async fn handle_restore(service: String, server: String, backup_file: String) -> Result<()> {
    let config = Config::load()?;
    info!(target: "kepler", command = "restore", service = %service, server = %server, backup_file = %backup_file, "Starting restore");

    match service.as_str() {
        "portainer" => {
            let backup_dir = config.backup_dir.as_deref().unwrap_or("/opt/backups");
            let backup_path = format!("{}/{}", backup_dir, backup_file);
            let ctx = prepare_server_deployment(&config, &server).await?;
            let ssh = &ctx.ssh;

            // Verify backup file exists
            let check_cmd = format!("test -f {} && echo 'exists' || echo 'missing'", backup_path);
            let check_output = ssh.execute(&check_cmd)?;
            let check_result_str = String::from_utf8_lossy(&check_output.stdout);
            let check_result = check_result_str.trim();
            if check_result != "exists" {
                anyhow::bail!("Backup file not found: {}", backup_path);
            }

            // Stop Portainer
            println!("{}", "  Stopping Portainer...".cyan());
            let stop_cmd = "cd /opt/portainer && docker compose stop portainer 2>/dev/null || docker stop portainer 2>/dev/null || true";
            ssh.execute_success(stop_cmd)?;

            // Remove existing volume data
            println!("{}", "  Removing existing Portainer data...".yellow());
            let remove_cmd = "docker volume rm portainer_portainer_data 2>/dev/null || true";
            ssh.execute_success(remove_cmd)?;

            // Restore from backup
            println!("{}", "  Restoring from backup...".cyan());
            let restore_cmd = format!(
                "docker run --rm -v portainer_portainer_data:/data -v {}:/backup alpine sh -c 'cd /data && tar xzf /backup/{}'",
                backup_dir, backup_file
            );
            ssh.execute_success(&restore_cmd)?;

            // Start Portainer again
            println!("{}", "  Starting Portainer...".cyan());
            let start_cmd = "cd /opt/portainer && docker compose up -d 2>/dev/null || docker start portainer 2>/dev/null || true";
            ssh.execute_success(start_cmd)?;

            println!(
                "{}",
                format!("  ✓ Restore completed from: {}", backup_path).green()
            );
            info!(target: "kepler", command = "restore", service = %service, server = %server, backup_file = %backup_file, "Restore completed");
        }
        _ => {
            anyhow::bail!(
                "Unknown service: {}. Supported services: portainer",
                service
            );
        }
    }
    Ok(())
}
