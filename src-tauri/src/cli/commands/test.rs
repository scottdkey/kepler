// Test command handler - tests services (all or specific)
use crate::config::Config;
use crate::services::{CloudflareService, PortainerService};
use crate::test::test_connectivity;
use anyhow::{Context, Result};
use colored::*;
use tracing::info;

pub async fn handle_test(service: Option<String>) -> Result<()> {
    let config = Config::load()?;

    if let Some(service_name) = service {
        info!(
            target: "kepler",
            command = "test",
            service = %service_name,
            "Testing specific service"
        );
        println!("{}", format!("Testing {}...", service_name).green());
        test_service(&service_name, &config).await?;
    } else {
        info!(target: "kepler", command = "test", "Testing all services");
        println!("{}", "Testing all services...".green());
        println!();

        // Test connectivity first
        println!("{}", "Testing server connectivity...".yellow());
        test_connectivity(&config).await?;
        println!();

        // Test each service
        let services = vec!["portainer", "cloudflare", "caddy", "adguard"];
        for service_name in services {
            println!("{}", format!("Testing {}...", service_name).yellow());
            let _ = test_service(service_name, &config).await;
            println!();
        }

        println!("{}", "✓ All service tests complete".green());
    }

    Ok(())
}

async fn test_service(service: &str, config: &Config) -> Result<()> {
    match service.to_lowercase().as_str() {
        "portainer" => {
            // Ensure environment variables are loaded from 1Password
            crate::config::load_env_vars()
                .context("Failed to load environment variables from 1Password")?;

            // Test basic configuration first
            if let Ok(portainer_url) = PortainerService::get_portainer_url(config) {
                println!("  Portainer URL: {}", portainer_url);

                // Check for API key or credentials (after loading from 1Password)
                let has_api_key = std::env::var("PORTAINER_API_KEY").is_ok();
                let has_credentials = std::env::var("PORTAINER_USER").is_ok()
                    && std::env::var("PORTAINER_PASSWORD").is_ok();

                if has_api_key {
                    println!("  ✓ Portainer API key found");
                } else if has_credentials {
                    println!("  ✓ Portainer username/password found");
                } else {
                    println!("  ⚠ Portainer API key or credentials not found");
                    println!("    Run 'kepler setup portainer' to configure");
                    return Ok(());
                }

                println!("  ✓ Portainer configuration valid");
                println!();

                // Run comprehensive API tests
                println!("{}", "Running comprehensive API tests...".cyan());
                if let Err(e) = PortainerService::test_api_operations(config).await {
                    println!("{}", format!("  ⚠ API tests failed: {}", e).yellow());
                }
            } else {
                println!("  ⚠ Could not determine Portainer URL");
                println!("    Set PORTAINER_URL or PORTAINER_SERVER environment variable");
            }
        }
        "cloudflare" => {
            if let Some(token) = CloudflareService::get_cloudflare_token() {
                println!("  ✓ Cloudflare API token found");
                // Test getting zone ID
                if let Ok(zone_id) =
                    CloudflareService::get_zone_id(&config.base_domain, &token).await
                {
                    println!("  ✓ Cloudflare zone ID retrieved: {}", zone_id);
                } else {
                    println!("  ⚠ Could not retrieve Cloudflare zone ID");
                }
            } else {
                println!("  ⚠ Cloudflare API token not found (run: kepler setup cloudflare)");
            }
        }
        "caddy" => {
            if let Some(caddy_server) = &config.caddy_server {
                println!("  Caddy server: {}", caddy_server);
                if config.server_exists(caddy_server) {
                    println!("  ✓ Caddy server configured");
                } else {
                    println!(
                        "  ⚠ Caddy server '{}' not found in configuration",
                        caddy_server
                    );
                }
            } else {
                println!("  ⚠ No Caddy server configured");
            }
        }
        "adguard" => {
            if let Some(adguard_host) = &config.adguard_config.host {
                println!("  AdGuard host: {}", adguard_host);
                if let Some(local_ip) = &config.adguard_config.local_ip {
                    println!("  AdGuard local IP: {}", local_ip);
                }
                println!("  ✓ AdGuard configuration found");
            } else {
                println!("  ⚠ No AdGuard host configured");
            }
        }
        _ => {
            println!("  ⚠ Unknown service: {}", service);
            println!("  Available services: portainer, cloudflare, caddy, adguard");
        }
    }
    Ok(())
}
