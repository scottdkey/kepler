use anyhow::{Context, Result};
use colored::*;
use crate::config::Config;
use crate::utils::SshClient;
use crate::utils::docker::DockerManager;
use crate::services::unraid::graphql::UnraidGraphQLClient;
use serde_json::json;

/// Container management abstraction that uses Unraid GraphQL API when available,
/// falls back to Docker CLI for non-Unraid servers
pub struct ContainerManager {
    is_unraid: bool,
    docker: Option<DockerManager>,
    graphql: Option<UnraidGraphQLClient>,
    ssh: Option<SshClient>,
}

impl ContainerManager {
    /// Create a new ContainerManager, detecting if server is Unraid
    pub async fn new(
        config: &Config,
        server_name: &str,
        ssh: SshClient,
    ) -> Result<Self> {
        let is_unraid = config.is_unraid(server_name);
        
        if is_unraid {
            // Always try to create GraphQL client first (default to Unraid API)
            let graphql = if let Some(unraid_config) = config.get_unraid_config(server_name) {
                let url = if unraid_config.url.starts_with("http") {
                    unraid_config.url.clone()
                } else {
                    format!("http://{}", unraid_config.url)
                };
                
                match UnraidGraphQLClient::from_server_url(
                    &url,
                    unraid_config.graphql_auth_token.clone(),
                ) {
                    Ok(client) => {
                        println!("{}", "  ✓ Using Unraid GraphQL API for container management".green());
                        Some(client)
                    }
                    Err(e) => {
                        println!("{}", format!("  ⚠ Could not connect to Unraid GraphQL API: {}", e).yellow());
                        println!("{}", "  Will fall back to Docker CLI if needed".yellow());
                        None
                    }
                }
            } else {
                println!("{}", "  ⚠ Unraid config not found, will use Docker CLI".yellow());
                None
            };
            
            // Always create DockerManager as fallback, even if GraphQL is available
            // This allows us to fall back if GraphQL operations fail
            Ok(Self {
                is_unraid: true,
                docker: Some(DockerManager::new(ssh.clone())), // Always available as fallback
                graphql,
                ssh: Some(ssh),
            })
        } else {
            Ok(Self {
                is_unraid: false,
                docker: Some(DockerManager::new(ssh.clone())),
                graphql: None,
                ssh: Some(ssh),
            })
        }
    }

    /// Deploy a container from a compose file
    /// For Unraid: Uses GraphQL API with parsed YAML (NO files on server, NO docker compose)
    /// For other servers: Uses docker compose CLI
    pub async fn compose_up(
        &self,
        _compose_cmd: &crate::utils::docker::DockerComposeCommand,
        compose_file: &str,
        env_file: Option<&str>,
    ) -> Result<()> {
        // For Unraid: MUST use GraphQL API with parsed YAML (read locally, no files on server)
        if self.is_unraid {
            if let Some(_graphql) = &self.graphql {
                // Read and parse compose file locally
                let compose_content = std::fs::read_to_string(compose_file)
                    .context(format!("Failed to read compose file: {}", compose_file))?;
                let compose: serde_yaml::Value = serde_yaml::from_str(&compose_content)
                    .context("Failed to parse docker-compose.yaml")?;
                
                // Load env vars locally if provided
                let env_vars = if let Some(env_file) = env_file {
                    Self::load_env_file_local(env_file)?
                } else {
                    std::collections::HashMap::new()
                };
                
                return self.compose_up_via_graphql(&compose, &env_vars).await;
            } else {
                anyhow::bail!("Unraid deployment requires GraphQL API - docker compose is not supported on Unraid");
            }
        }
        
        // For non-Unraid servers: use docker compose CLI
        if let Some(ref docker) = self.docker {
            docker.compose_up(_compose_cmd, compose_file, env_file).await
        } else {
            anyhow::bail!("No container management method available")
        }
    }
    
    /// Load environment variables from a local file
    fn load_env_file_local(env_file: &str) -> Result<std::collections::HashMap<String, String>> {
        let content = std::fs::read_to_string(env_file)
            .context(format!("Failed to read env file: {}", env_file))?;
        let mut env_vars = std::collections::HashMap::new();
        
        for line in content.lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            if let Some((key, value)) = line.split_once('=') {
                env_vars.insert(key.trim().to_string(), value.trim().to_string());
            }
        }
        
        Ok(env_vars)
    }

    /// Stop containers from a compose file
    /// For Unraid: Uses GraphQL API with parsed YAML (NO files on server, NO docker compose)
    /// For other servers: Uses docker compose CLI
    pub async fn compose_down(
        &self,
        _compose_cmd: &crate::utils::docker::DockerComposeCommand,
        compose_file: &str,
    ) -> Result<()> {
        // For Unraid: MUST use GraphQL API with parsed YAML (read locally, no files on server)
        if self.is_unraid {
            if let Some(_graphql) = &self.graphql {
                // Read and parse compose file locally
                let compose_content = std::fs::read_to_string(compose_file)
                    .context(format!("Failed to read compose file: {}", compose_file))?;
                let compose: serde_yaml::Value = serde_yaml::from_str(&compose_content)
                    .context("Failed to parse docker-compose.yaml")?;
                
                return self.compose_down_via_graphql(&compose).await;
            } else {
                anyhow::bail!("Unraid deployment requires GraphQL API - docker compose is not supported on Unraid");
            }
        }
        
        // For non-Unraid servers: use docker compose CLI
        if let Some(ref docker) = self.docker {
            docker.compose_down(_compose_cmd, compose_file).await
        } else {
            anyhow::bail!("No container management method available")
        }
    }

    /// Create a Docker network
    /// Defaults to Unraid GraphQL API, falls back to docker CLI if GraphQL is unavailable
    pub async fn create_network(&self, network_name: &str) -> Result<()> {
        // Try GraphQL first if available (default for Unraid)
        if self.is_unraid && self.graphql.is_some() {
            match self.create_network_via_graphql(network_name).await {
                Ok(()) => return Ok(()),
                Err(e) => {
                    println!("{}", format!("  ⚠ GraphQL network creation failed: {}", e).yellow());
                    println!("{}", "  Falling back to docker CLI...".yellow());
                    // Fall through to docker CLI fallback
                }
            }
        }
        
        // Fall back to docker CLI
        if let Some(ref docker) = self.docker {
            docker.create_network(network_name).await
        } else {
            anyhow::bail!("No container management method available")
        }
    }

    /// Remove a Docker network
    pub async fn remove_network(&self, network_name: &str) -> Result<()> {
        if self.is_unraid && self.graphql.is_some() {
            self.remove_network_via_graphql(network_name).await
        } else if let Some(ref docker) = self.docker {
            docker.remove_network(network_name).await
        } else {
            anyhow::bail!("No container management method available")
        }
    }

    /// Check if Docker is installed
    pub async fn check_docker(&self) -> Result<bool> {
        if let Some(ref docker) = self.docker {
            docker.check_docker().await
        } else {
            // For Unraid with GraphQL, assume Docker is available
            Ok(true)
        }
    }

    /// Ensure docker compose is available (returns command type)
    pub async fn ensure_docker_compose(&self) -> Result<crate::utils::docker::DockerComposeCommand> {
        if let Some(ref docker) = self.docker {
            docker.ensure_docker_compose().await
        } else {
            // For Unraid with GraphQL, we don't need docker compose CLI
            // Return a placeholder
            Ok(crate::utils::docker::DockerComposeCommand::Plugin)
        }
    }

    /// Run a container using docker run command
    pub async fn run_container(&self, container_name: &str, image: &str, args: &[&str]) -> Result<()> {
        if self.is_unraid && self.graphql.is_some() {
            self.run_container_via_graphql(container_name, image, args).await
        } else {
            self.run_container_via_cli(container_name, image, args).await
        }
    }

    /// Stop a container
    pub async fn stop_container(&self, container_name: &str) -> Result<()> {
        if self.is_unraid && self.graphql.is_some() {
            self.stop_container_via_graphql(container_name).await
        } else {
            self.stop_container_via_cli(container_name).await
        }
    }

    /// Remove a container
    pub async fn remove_container(&self, container_name: &str) -> Result<()> {
        if self.is_unraid && self.graphql.is_some() {
            self.remove_container_via_graphql(container_name).await
        } else {
            self.remove_container_via_cli(container_name).await
        }
    }

    /// Stop and remove a container (convenience method)
    pub async fn stop_and_remove_container(&self, container_name: &str) -> Result<()> {
        let _ = self.stop_container(container_name).await; // Ignore errors if not running
        self.remove_container(container_name).await
    }

    // GraphQL-based implementations

    async fn compose_up_via_graphql(
        &self,
        compose: &serde_yaml::Value,
        env_vars: &std::collections::HashMap<String, String>,
    ) -> Result<()> {
        let graphql = self.graphql.as_ref()
            .context("GraphQL client not available")?;

        let ssh = self.ssh.as_ref()
            .context("SSH client not available")?;

        println!("{}", "  Using Unraid GraphQL API for deployment".green());

        // Verify GraphQL API is accessible
        let _schema = graphql.introspect().await
            .context("Failed to connect to Unraid GraphQL API")?;

        // Deploy parsed compose YAML via GraphQL API (no files on server)
        crate::services::unraid::compose_to_graphql::deploy_compose_via_graphql(
            graphql,
            ssh,
            compose,
            env_vars,
        ).await?;

        Ok(())
    }
    
    /// Verify containers are running via GraphQL
    async fn verify_containers_via_graphql(
        &self,
        graphql: &UnraidGraphQLClient,
        _compose_file: &str,
    ) -> Result<()> {
        // Try to query container status via GraphQL
        // This is a placeholder - we'd need to know the container names from the compose file
        // For now, just confirm GraphQL is working
        let _schema = graphql.introspect().await?;
        println!("{}", "  ✓ GraphQL API is accessible".green());
        Ok(())
    }

    async fn compose_down_via_graphql(&self, compose: &serde_yaml::Value) -> Result<()> {
        let graphql = self.graphql.as_ref()
            .context("GraphQL client not available")?;
        let ssh = self.ssh.as_ref()
            .context("SSH client not available")?;
        
        println!("{}", "  Using Unraid GraphQL API for container management".green());
        
        // Verify GraphQL API is accessible
        let _schema = graphql.introspect().await
            .context("Failed to connect to Unraid GraphQL API")?;
        
        // Stop containers from parsed compose YAML via GraphQL API (no files on server)
        crate::services::unraid::compose_to_graphql::stop_compose_via_graphql(
            graphql,
            ssh,
            compose,
        ).await?;
        
        Ok(())
    }

    async fn create_network_via_graphql(&self, network_name: &str) -> Result<()> {
        let graphql = self.graphql.as_ref()
            .context("GraphQL client not available")?;
        
        // Try to find a createNetwork mutation
        let mutation = r#"
            mutation CreateNetwork($name: String!, $driver: String) {
                createDockerNetwork(name: $name, driver: $driver) {
                    id
                    name
                }
            }
        "#;
        
        let variables = json!({
            "name": network_name,
            "driver": "bridge" // Default driver
        });
        
        // Try the mutation, but fall back to Docker CLI if it fails
        match graphql.query::<serde_json::Value>(mutation, Some(variables)).await {
            Ok(_) => {
                println!("{}", format!("  ✓ Network {} created via GraphQL", network_name).green());
                Ok(())
            }
            Err(_) => {
                // Fall back to Docker CLI
                let ssh = self.ssh.as_ref()
                    .context("SSH client not available")?;
                let cmd = format!("docker network create {} 2>/dev/null || true", network_name);
                ssh.execute(&cmd)?;
                Ok(())
            }
        }
    }

    async fn remove_network_via_graphql(&self, network_name: &str) -> Result<()> {
        let ssh = self.ssh.as_ref()
            .context("SSH client not available")?;
        
        // For now, use Docker CLI
        let cmd = format!("docker network rm {} 2>/dev/null || true", network_name);
        ssh.execute(&cmd)?;
        Ok(())
    }

    // Container run/stop/remove implementations

    async fn run_container_via_graphql(
        &self,
        container_name: &str,
        image: &str,
        args: &[&str],
    ) -> Result<()> {
        let graphql = self.graphql.as_ref()
            .context("GraphQL client not available")?;
        let _ssh = self.ssh.as_ref()
            .context("SSH client not available")?;

        // Try to find a runContainer mutation
        let mutation = r#"
            mutation RunContainer($name: String!, $image: String!, $args: [String!]) {
                runDockerContainer(name: $name, image: $image, args: $args) {
                    id
                    name
                    status
                }
            }
        "#;

        let variables = json!({
            "name": container_name,
            "image": image,
            "args": args
        });

        // Try the mutation, but fall back to Docker CLI if it fails
        match graphql.query::<serde_json::Value>(mutation, Some(variables)).await {
            Ok(_) => {
                println!("{}", format!("  ✓ Container {} started via GraphQL", container_name).green());
                Ok(())
            }
            Err(_) => {
                // Fall back to Docker CLI
                self.run_container_via_cli(container_name, image, args).await
            }
        }
    }

    async fn run_container_via_cli(
        &self,
        container_name: &str,
        image: &str,
        args: &[&str],
    ) -> Result<()> {
        let ssh = self.ssh.as_ref()
            .context("SSH client not available")?;

        // Build docker run command
        let mut cmd = format!("docker run -d --name {} {}", container_name, image);
        for arg in args {
            cmd.push_str(" ");
            cmd.push_str(arg);
        }

        let output = ssh.execute(&cmd)?;
        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            anyhow::bail!("Failed to run container {}: {}", container_name, stderr);
        }

        Ok(())
    }

    async fn stop_container_via_graphql(&self, container_name: &str) -> Result<()> {
        let graphql = self.graphql.as_ref()
            .context("GraphQL client not available")?;

        // Try to find a stopContainer mutation
        let mutation = r#"
            mutation StopContainer($name: String!) {
                stopDockerContainer(name: $name) {
                    id
                    name
                    status
                }
            }
        "#;

        let variables = json!({
            "name": container_name
        });

        // Try the mutation, but fall back to Docker CLI if it fails
        match graphql.query::<serde_json::Value>(mutation, Some(variables)).await {
            Ok(_) => Ok(()),
            Err(_) => {
                // Fall back to Docker CLI
                self.stop_container_via_cli(container_name).await
            }
        }
    }

    async fn stop_container_via_cli(&self, container_name: &str) -> Result<()> {
        let ssh = self.ssh.as_ref()
            .context("SSH client not available")?;

        let cmd = format!("docker stop {} 2>/dev/null || true", container_name);
        ssh.execute(&cmd)?;
        Ok(())
    }

    async fn remove_container_via_graphql(&self, container_name: &str) -> Result<()> {
        let graphql = self.graphql.as_ref()
            .context("GraphQL client not available")?;

        // Try to find a removeContainer mutation
        let mutation = r#"
            mutation RemoveContainer($name: String!) {
                removeDockerContainer(name: $name) {
                    id
                    name
                }
            }
        "#;

        let variables = json!({
            "name": container_name
        });

        // Try the mutation, but fall back to Docker CLI if it fails
        match graphql.query::<serde_json::Value>(mutation, Some(variables)).await {
            Ok(_) => Ok(()),
            Err(_) => {
                // Fall back to Docker CLI
                self.remove_container_via_cli(container_name).await
            }
        }
    }

    async fn remove_container_via_cli(&self, container_name: &str) -> Result<()> {
        let ssh = self.ssh.as_ref()
            .context("SSH client not available")?;

        let cmd = format!("docker rm {} 2>/dev/null || true", container_name);
        ssh.execute(&cmd)?;
        Ok(())
    }
}

