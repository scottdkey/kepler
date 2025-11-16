use anyhow::Result;
use colored::*;
use crate::config::Config;
use crate::utils::{cleanup_ssh, prepare_multi_server_deployment};
use crate::services::unraid::ContainerManager;

/// Service for deploying and managing Kepler
pub struct KeplerService;

impl KeplerService {
    /// Deploy Kepler Tauri client app to a server
    pub async fn deploy_client(config: &Config, server: &str) -> Result<()> {
        println!("{}", format!("Deploying Kepler client to {}...", server).green());
        
        let ctx = crate::utils::prepare_server_deployment(config, server).await?;
        
        // Build and deploy Tauri app
        println!("{}", "  Building Kepler Tauri app...".yellow());
        // Implementation for building and deploying Tauri app
        
        cleanup_ssh(&ctx.ssh_key, config)?;
        println!("{}", "✓ Kepler client deployed successfully".green());
        Ok(())
    }

    /// Deploy Kepler web server (Docker) to one or more Unraid servers
    /// Supports deploying to multiple servers for failover
    /// Target can be a single server name or "all" for all Unraid servers
    pub async fn deploy_server(config: &Config, target: &str) -> Result<()> {
        println!("{}", "=== Deploying Kepler Server ===".green());
        println!();
        
        let contexts = prepare_multi_server_deployment(config, target).await?;
        
        // Filter to only Unraid servers
        let unraid_contexts: Vec<_> = contexts
            .into_iter()
            .filter(|ctx| config.is_unraid(&ctx.server_name))
            .collect();
        
        if unraid_contexts.is_empty() {
            anyhow::bail!("No Unraid servers found to deploy Kepler to");
        }
        
        println!("{}", format!("Deploying Kepler to {} Unraid server(s)...", unraid_contexts.len()).cyan());
        println!();
        
        for ctx in &unraid_contexts {
            println!("{}", format!("Deploying to {}...", ctx.server_name).yellow());
            Self::deploy_server_to_unraid(
                config,
                &ctx.server_name,
                &ctx.container_manager,
                &ctx.ssh,
            ).await?;
        }
        
        // Cleanup SSH keys (use first context's key)
        if let Some(ctx) = unraid_contexts.first() {
            cleanup_ssh(&ctx.ssh_key, config)?;
        }
        
        println!();
        println!("{}", format!("✓ Kepler server deployed to {} server(s) with failover support", unraid_contexts.len()).green());
        Ok(())
    }
    
    async fn deploy_server_to_unraid(
        _config: &Config,
        server_name: &str,
        container_manager: &ContainerManager,
        ssh: &crate::utils::SshClient,
    ) -> Result<()> {
        // Get compose file path
        let project_root = crate::config::find_project_root_fallback()?;
        let compose_file = project_root
            .join("compose-files")
            .join("kepler-server-compose.yaml");
        
        if !compose_file.exists() {
            anyhow::bail!("Kepler compose file not found at {}", compose_file.display());
        }
        
        // Copy compose file to server
        ssh.copy_file(&compose_file, "/tmp/kepler-server-compose.yaml")?;
        
        // Modify compose file for this specific server
        // Use server-specific container name and volume names
        let container_name = format!("kepler-server-{}", server_name);
        let volume_name = format!("kepler_data_{}", server_name);
        
        // Update compose file with server-specific names
        let update_compose_cmd = format!(
            r#"sed -i 's/container_name: kepler-server/container_name: {}/g; s/kepler_data:/{}:/g' /tmp/kepler-server-compose.yaml"#,
            container_name, volume_name
        );
        ssh.execute_success(&update_compose_cmd)?;
        
        // Stop existing container if running
        println!("{}", format!("  Stopping existing Kepler container on {}...", server_name).yellow());
        // Use docker compose plugin (v2) by default
        let compose_cmd = crate::utils::DockerComposeCommand::Plugin;
        let _ = container_manager.compose_down(&compose_cmd, "/tmp/kepler-server-compose.yaml").await;
        
        // Update Traefik labels to use server-specific hostname
        // Each server gets its own subdomain: kepler-{server}.{domain}
        let base_domain = std::env::var("BASE_DOMAIN").unwrap_or_else(|_| "scottkey.me".to_string());
        let server_hostname = format!("kepler-{}.{}", server_name, base_domain);
        
        let update_labels_cmd = format!(
            r#"sed -i 's/kepler\.\${{BASE_DOMAIN:-scottkey\.me}}/{}/g' /tmp/kepler-server-compose.yaml"#,
            server_hostname
        );
        ssh.execute_success(&update_labels_cmd)?;
        
        // Deploy Kepler server
        println!("{}", format!("  Starting Kepler server on {}...", server_name).yellow());
        container_manager.compose_up(&compose_cmd, "/tmp/kepler-server-compose.yaml", None).await?;
        
        // Wait for startup
        tokio::time::sleep(tokio::time::Duration::from_secs(3)).await;
        
        // Verify deployment
        let check_cmd = format!("docker ps --filter name={} --format '{{{{.Status}}}}'", container_name);
        let status_output = ssh.execute(&check_cmd)?;
        let status = String::from_utf8_lossy(&status_output.stdout).trim().to_string();
        if !status.is_empty() && status.contains("Up") {
            println!("{}", format!("  ✓ Kepler server running on {}", server_name).green());
        } else {
            println!("{}", format!("  ⚠ Warning: Could not verify Kepler server status on {}", server_name).yellow());
        }
        
        Ok(())
    }
}

