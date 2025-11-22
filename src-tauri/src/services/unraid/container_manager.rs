use crate::config::Config;
use crate::services::unraid::graphql::UnraidGraphQLClient;
use crate::utils::docker::DockerManager;
use crate::utils::SshClient;
use anyhow::{Context, Result};
use colored::*;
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
    pub async fn new(config: &Config, server_name: &str, ssh: SshClient) -> Result<Self> {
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
                        println!(
                            "{}",
                            "  ✓ Using Unraid GraphQL API for container management".green()
                        );
                        Some(client)
                    }
                    Err(e) => {
                        println!(
                            "{}",
                            format!("  ⚠ Could not connect to Unraid GraphQL API: {}", e).yellow()
                        );
                        println!("{}", "  Will fall back to Docker CLI if needed".yellow());
                        None
                    }
                }
            } else {
                println!(
                    "{}",
                    "  ⚠ Unraid config not found, will use Docker CLI".yellow()
                );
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
    /// Always uses docker compose CLI via SSH (compose file must be copied to server first)
    pub async fn compose_up(
        &self,
        compose_cmd: &crate::utils::docker::DockerComposeCommand,
        compose_file: &str,
        env_file: Option<&str>,
    ) -> Result<()> {
        // Always use docker compose CLI via SSH
        if let Some(ref docker) = self.docker {
            docker.compose_up(compose_cmd, compose_file, env_file).await
        } else {
            anyhow::bail!("No container management method available")
        }
    }

    /// Stop containers from a compose file
    /// Always uses docker compose CLI via SSH (compose file must be copied to server first)
    pub async fn compose_down(
        &self,
        compose_cmd: &crate::utils::docker::DockerComposeCommand,
        compose_file: &str,
    ) -> Result<()> {
        // Always use docker compose CLI via SSH
        if let Some(ref docker) = self.docker {
            docker.compose_down(compose_cmd, compose_file).await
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
    pub async fn ensure_docker_compose(
        &self,
    ) -> Result<crate::utils::docker::DockerComposeCommand> {
        if let Some(ref docker) = self.docker {
            docker.ensure_docker_compose().await
        } else {
            // For Unraid with GraphQL, we don't need docker compose CLI
            // Return a placeholder
            Ok(crate::utils::docker::DockerComposeCommand::Plugin)
        }
    }

    /// Run a container using docker run command
    /// Always uses Docker CLI via SSH
    pub async fn run_container(
        &self,
        container_name: &str,
        image: &str,
        args: &[&str],
    ) -> Result<()> {
        // Always use Docker CLI via SSH
        self.run_container_via_cli(container_name, image, args)
            .await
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

    async fn remove_network_via_graphql(&self, network_name: &str) -> Result<()> {
        let ssh = self.ssh.as_ref().context("SSH client not available")?;

        // For now, use Docker CLI
        let cmd = format!("docker network rm {} 2>/dev/null || true", network_name);
        ssh.execute(&cmd)?;
        Ok(())
    }

    // Container run/stop/remove implementations

    async fn run_container_via_cli(
        &self,
        container_name: &str,
        image: &str,
        args: &[&str],
    ) -> Result<()> {
        let ssh = self.ssh.as_ref().context("SSH client not available")?;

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
        let graphql = self
            .graphql
            .as_ref()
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
        match graphql
            .query::<serde_json::Value>(mutation, Some(variables))
            .await
        {
            Ok(_) => Ok(()),
            Err(_) => {
                // Fall back to Docker CLI
                self.stop_container_via_cli(container_name).await
            }
        }
    }

    async fn stop_container_via_cli(&self, container_name: &str) -> Result<()> {
        let ssh = self.ssh.as_ref().context("SSH client not available")?;

        let cmd = format!("docker stop {} 2>/dev/null || true", container_name);
        ssh.execute(&cmd)?;
        Ok(())
    }

    async fn remove_container_via_graphql(&self, container_name: &str) -> Result<()> {
        let graphql = self
            .graphql
            .as_ref()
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
        match graphql
            .query::<serde_json::Value>(mutation, Some(variables))
            .await
        {
            Ok(_) => Ok(()),
            Err(_) => {
                // Fall back to Docker CLI
                self.remove_container_via_cli(container_name).await
            }
        }
    }

    async fn remove_container_via_cli(&self, container_name: &str) -> Result<()> {
        let ssh = self.ssh.as_ref().context("SSH client not available")?;

        let cmd = format!("docker rm {} 2>/dev/null || true", container_name);
        ssh.execute(&cmd)?;
        Ok(())
    }
}
