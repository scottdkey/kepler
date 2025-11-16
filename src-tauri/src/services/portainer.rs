use anyhow::Result;
use colored::*;
use crate::config::Config;
use crate::services::unraid::ContainerManager;
use crate::utils::{cleanup_ssh, prepare_multi_server_deployment};

/// Service for deploying and managing Portainer
pub struct PortainerService;

impl PortainerService {
    /// Deploy Portainer agent to specified server(s)
    pub async fn deploy_agent(config: &Config, target: &str) -> Result<()> {
        let contexts = prepare_multi_server_deployment(config, target).await?;

        for ctx in &contexts {
            println!("{}", format!("Deploying to {}...", ctx.server_name).yellow());
            Self::deploy_agent_to_server(&ctx.container_manager, &ctx.ssh, &ctx.server_name).await?;
        }

        // Cleanup SSH keys (use first context's key)
        if let Some(ctx) = contexts.first() {
            cleanup_ssh(&ctx.ssh_key, config)?;
        }
        println!("{}", "✓ Portainer agent deployed successfully".green());
        Ok(())
    }

    async fn deploy_agent_to_server(
        container_manager: &ContainerManager,
        _ssh: &crate::utils::SshClient,
        hostname: &str,
    ) -> Result<()> {
        println!("{}", format!("  Deploying Portainer agent on {}...", hostname).yellow());
        
        // Stop and remove existing agent if running
        let _ = container_manager.stop_and_remove_container("portainer_agent").await;
        
        // Deploy new agent using ContainerManager (will use GraphQL API if available)
        container_manager.run_container(
            "portainer_agent",
            "portainer/agent:latest",
            &[
                "--restart=always",
                "-v", "/var/run/docker.sock:/var/run/docker.sock:ro",
                "-v", "/var/lib/docker/volumes:/var/lib/docker/volumes:ro",
            ],
        ).await?;
        
        println!("{}", format!("  ✓ Portainer agent deployed on {}", hostname).green());
        Ok(())
    }

    /// Deploy Portainer host locally
    pub async fn deploy_host_local(_config: &Config) -> Result<()> {
        println!("{}", "Deploying Portainer host locally...".yellow());
        println!("{}", "  Portainer host deployment for local Docker Desktop".yellow());
        println!("{}", "  Use Docker Desktop's Portainer extension or deploy manually".yellow());
        Ok(())
    }

    /// Deploy Portainer host to a specific server
    pub async fn deploy_host_to_server(config: &Config, server_name: &str) -> Result<()> {
        println!("{}", format!("Deploying Portainer Host to {}...", server_name).green());
        
        let ctx = crate::utils::prepare_server_deployment(config, server_name).await?;
        let container_manager = &ctx.container_manager;
        let ssh = &ctx.ssh;
        let compose_cmd = ctx.compose_cmd.clone();
        
        // Copy compose file if it exists
        let compose_file = config.project_root
            .join("compose-files")
            .join("portainer-host-compose.yaml");
        
        if compose_file.exists() {
            ssh.copy_file(&compose_file, "/tmp/portainer-host-compose.yaml")?;
            container_manager.compose_down(&compose_cmd, "/tmp/portainer-host-compose.yaml").await?;
            container_manager.compose_up(&compose_cmd, "/tmp/portainer-host-compose.yaml", None).await?;
            println!("{}", format!("  ✓ Portainer host deployed to {}", server_name).green());
        } else {
            println!("{}", "  ⚠ Portainer host compose file not found, using default deployment".yellow());
            // Deploy using default Portainer host image via ContainerManager
            let _ = container_manager.stop_and_remove_container("portainer").await;
            
            container_manager.run_container(
                "portainer",
                "portainer/portainer-ce:latest",
                &[
                    "--restart=always",
                    "-p", "9000:9000",
                    "-p", "9443:9443",
                    "-v", "/var/run/docker.sock:/var/run/docker.sock:ro",
                    "-v", "portainer_data:/data",
                ],
            ).await?;
            
            println!("{}", format!("  ✓ Portainer host deployed to {}", server_name).green());
        }
        
        cleanup_ssh(&ctx.ssh_key, config)?;
        Ok(())
    }
}

