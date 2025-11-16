use anyhow::Result;
use colored::*;
use crate::config::Config;
use crate::utils::prepare_multi_server_deployment;

/// Service for cleaning up deployed services
pub struct CleanupService;

impl CleanupService {
    /// Cleanup services on specified server(s)
    pub async fn cleanup_services(config: &Config, target: &str) -> Result<()> {
        println!("{}", "=== Service Cleanup ===".green());
        println!();
        
        let contexts = prepare_multi_server_deployment(config, target).await?;
        
        for ctx in &contexts {
            println!("{}", format!("Cleaning up services on {}...", ctx.server_name).yellow());
            
            // Stop and remove containers
            println!("{}", "  Stopping containers...".yellow());
            let compose_cmd = ctx.compose_cmd.clone();
            
            // Try to stop portainer agent
            let _ = ctx.container_manager.compose_down(&compose_cmd, "/tmp/portainer-agent-compose.yaml").await;
            
            // Try to stop traefik
            let _ = ctx.container_manager.compose_down(&compose_cmd, "/tmp/traefik-compose.yaml").await;
            
            // Try to stop kepler server
            let _ = ctx.container_manager.compose_down(&compose_cmd, "/tmp/kepler-server-compose.yaml").await;
            
            // Remove network (only if no containers are using it)
            println!("{}", "  Removing traefik_network...".yellow());
            let _ = ctx.container_manager.remove_network("traefik_network").await;
            
            println!("{}", format!("  ✓ Cleanup complete for {}", ctx.server_name).green());
        }
        
        println!();
        println!("{}", "✓ Service cleanup complete".green());
        Ok(())
    }
}

