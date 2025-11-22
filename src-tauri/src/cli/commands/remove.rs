use super::service_actions::handle_service_action;
use crate::config::Config;
use anyhow::Result;
use colored::*;
use tracing::info;

pub async fn handle_remove(server: String, service: Option<String>) -> Result<()> {
    let config = Config::load()?;

    // Verify server exists in config
    if !config.server_exists(&server) {
        anyhow::bail!(
            "Server '{}' not found in configuration. Available servers: {:?}",
            server,
            config.servers
        );
    }

    info!(
        target: "kepler",
        command = "remove",
        server = %server,
        service = ?service,
        "Removing service from server"
    );

    if let Some(service_name) = service {
        println!(
            "{}",
            format!("Removing {} from {}...", service_name, server).yellow()
        );
        handle_service_action(
            "uninstall",
            &service_name,
            Some(&server),
            &config,
            false,
            false,
            false,
        )
        .await?;
    } else {
        println!(
            "{}",
            format!("Removing all services from {}...", server).yellow()
        );
        // Remove all common services
        let services = vec!["kepler", "portainer", "caddy"];
        for service_name in services {
            println!("{}", format!("  Removing {}...", service_name).cyan());
            let _ = handle_service_action(
                "uninstall",
                service_name,
                Some(&server),
                &config,
                false,
                false,
                false,
            )
            .await;
        }
    }

    println!("{}", format!("✓ Removal from {} complete", server).green());
    Ok(())
}
