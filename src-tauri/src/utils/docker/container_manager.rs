use crate::config::Config;
use crate::utils::docker::DockerManager;
use crate::utils::SshClient;
use anyhow::{Context, Result};

#[cfg(feature = "generated-types")]
use crate::services::unraid::graphql::UnraidGraphQLClient;
#[cfg(feature = "generated-types")]
use crate::services::unraid::TypedUnraidClient;

use crate::services::portainer::api::PortainerApiClient;

/// Container management abstraction that uses Unraid GraphQL API or Portainer API when available,
/// falls back to Docker CLI for other servers
pub struct ContainerManager {
    is_unraid: bool,
    docker: Option<DockerManager>,
    #[cfg(feature = "generated-types")]
    typed_client: Option<TypedUnraidClient>,
    #[cfg(feature = "generated-types")]
    raw_client: Option<UnraidGraphQLClient>, // Store raw client for custom mutations
    portainer_client: Option<PortainerApiClient>,
    portainer_endpoint_id: Option<u64>, // Store endpoint ID for Docker proxy API
    ssh: Option<SshClient>,
}

impl ContainerManager {
    /// Create a new ContainerManager, detecting if server is Unraid or has Portainer
    pub async fn new(config: &Config, server_name: &str, ssh: SshClient) -> Result<Self> {
        let is_unraid = config.is_unraid(server_name);

        #[cfg(feature = "generated-types")]
        let (typed_client, raw_client) = if is_unraid {
            // Try to create typed client using generated SDK
            match crate::services::unraid::UnraidService::create_client(config, server_name) {
                Ok(client) => {
                    let typed_client = TypedUnraidClient::new(client.clone());
                    println!(
                        "{}",
                        "  ✓ Using Unraid GraphQL API for container management"
                    );
                    (Some(typed_client), Some(client))
                }
                Err(e) => {
                    println!("  ⚠ Could not connect to Unraid GraphQL API: {}", e);
                    println!("  Will fall back to Docker CLI if needed");
                    (None, None)
                }
            }
        } else {
            (None, None)
        };

        // Try to detect and connect to Portainer
        let (portainer_client, portainer_endpoint_id) = if !is_unraid {
            // Only try Portainer if not Unraid (Unraid GraphQL takes precedence)
            Self::detect_portainer(config, server_name).await
        } else {
            (None, None)
        };

        // Always create DockerManager as fallback, even if API is available
        // This allows us to fall back if API operations fail
        Ok(Self {
            is_unraid,
            docker: Some(DockerManager::new(ssh.clone())),
            #[cfg(feature = "generated-types")]
            typed_client,
            #[cfg(feature = "generated-types")]
            raw_client,
            portainer_client,
            portainer_endpoint_id,
            ssh: Some(ssh),
        })
    }

    /// Detect if Portainer is available for this server and get endpoint ID
    async fn detect_portainer(
        config: &Config,
        server_name: &str,
    ) -> (Option<PortainerApiClient>, Option<u64>) {
        // Get Portainer URL and API key
        let portainer_url =
            match crate::services::portainer::PortainerService::get_portainer_url(config) {
                Ok(url) => url,
                Err(_) => return (None, None),
            };

        let api_key = std::env::var("PORTAINER_API_KEY")
            .ok()
            .filter(|k| !k.trim().is_empty());

        if api_key.is_none() {
            return (None, None);
        }

        // Try to create Portainer client
        match PortainerApiClient::new(&portainer_url, api_key.as_ref().unwrap()).await {
            Ok(client) => {
                // Find endpoint for this server
                match client.find_endpoint(server_name).await {
                    Ok(Some(endpoint)) => {
                        println!(
                            "  ✓ Using Portainer API for container management (endpoint: {})",
                            endpoint.name
                        );
                        (Some(client), Some(endpoint.id))
                    }
                    Ok(None) => {
                        println!(
                            "  ⚠ Portainer available but endpoint '{}' not found",
                            server_name
                        );
                        (None, None)
                    }
                    Err(e) => {
                        println!("  ⚠ Could not find Portainer endpoint: {}", e);
                        (None, None)
                    }
                }
            }
            Err(e) => {
                println!("  ⚠ Could not connect to Portainer: {}", e);
                (None, None)
            }
        }
    }

    /// Check if the docker host is Unraid
    pub fn is_unraid(&self) -> bool {
        self.is_unraid
    }

    /// Get Docker information (containers, networks)
    pub async fn get_docker_info(&self) -> Result<serde_json::Value> {
        #[cfg(feature = "generated-types")]
        if self.is_unraid {
            if let Some(ref client) = self.typed_client {
                match client.docker_query().await {
                    Ok(response) => {
                        return Ok(serde_json::to_value(response.data)?);
                    }
                    Err(e) => {
                        eprintln!("Failed to get docker info via GraphQL: {}", e);
                        // Fall through to Portainer or CLI
                    }
                }
            }
        }

        // Try Portainer Docker proxy API
        if let (Some(ref client), Some(endpoint_id)) =
            (&self.portainer_client, self.portainer_endpoint_id)
        {
            match Self::portainer_docker_request(
                client,
                endpoint_id,
                "GET",
                "/containers/json?all=1",
                None,
            )
            .await
            {
                Ok(containers) => {
                    return Ok(serde_json::json!({
                        "containers": containers
                    }));
                }
                Err(e) => {
                    eprintln!("Failed to get docker info via Portainer: {}", e);
                    // Fall through to CLI
                }
            }
        }

        // Fall back to Docker CLI
        let ssh = self.ssh.as_ref().context("SSH client not available")?;
        let output = ssh.execute("docker ps -a --format json")?;
        let stdout = String::from_utf8_lossy(&output.stdout);

        // Parse JSON lines
        let containers: Vec<serde_json::Value> = stdout
            .lines()
            .filter_map(|line| serde_json::from_str(line).ok())
            .collect();

        Ok(serde_json::json!({
            "containers": containers
        }))
    }

    /// Execute a Docker API request through Portainer proxy
    async fn portainer_docker_request(
        client: &PortainerApiClient,
        endpoint_id: u64,
        method: &str,
        path: &str,
        body: Option<serde_json::Value>,
    ) -> Result<serde_json::Value> {
        use reqwest::Client;
        let http_client = Client::new();

        // Portainer Docker proxy endpoint: /api/endpoints/{id}/docker{path}
        let url = format!(
            "{}/api/endpoints/{}/docker{}",
            client.base_url(),
            endpoint_id,
            path
        );

        let mut request = match method {
            "GET" => http_client.get(&url),
            "POST" => http_client.post(&url),
            "DELETE" => http_client.delete(&url),
            _ => anyhow::bail!("Unsupported HTTP method: {}", method),
        };

        // Add authentication
        if client.is_jwt() {
            request = request.header("Authorization", format!("Bearer {}", client.api_key()));
        } else {
            request = request.header("X-API-Key", client.api_key());
        }

        // Add body if provided
        if let Some(body) = body {
            request = request.json(&body);
        }

        let response = request
            .send()
            .await
            .context("Failed to execute Docker request via Portainer")?;

        let status = response.status();
        if !status.is_success() {
            let error_text = response.text().await.unwrap_or_default();
            anyhow::bail!("Portainer Docker API error: {} - {}", status, error_text);
        }

        let result: serde_json::Value = response
            .json()
            .await
            .context("Failed to parse Portainer Docker API response")?;

        Ok(result)
    }

    /// Start a container by name
    pub async fn start_container(&self, container_name: &str) -> Result<()> {
        #[cfg(feature = "generated-types")]
        if self.is_unraid {
            if let Some(ref client) = self.typed_client {
                // Get all containers to find the one by name
                match client.docker_query().await {
                    Ok(response) => {
                        // Find container by name (check both name and names array)
                        let container = response.data.containers.iter().find(|c| {
                            c.names.iter().any(|n| {
                                n == container_name
                                    || n.strip_prefix("/").unwrap_or(n) == container_name
                            })
                        });

                        if let Some(container) = container {
                            // Try to start using GraphQL mutation with container ID
                            let mutation = format!(
                                r#"mutation StartContainer {{
                                    docker {{
                                        start(id: "{}") {{
                                            id
                                            names
                                            state
                                        }}
                                    }}
                                }}"#,
                                container.id
                            );

                            // Use the stored raw client to send the custom mutation
                            if let Some(ref raw_client) = self.raw_client {
                                match raw_client.query::<serde_json::Value>(&mutation, None).await {
                                    Ok(_) => {
                                        // Verify it started
                                        tokio::time::sleep(tokio::time::Duration::from_millis(500))
                                            .await;
                                        if self.is_container_running(container_name).await? {
                                            return Ok(());
                                        }
                                    }
                                    Err(e) => {
                                        eprintln!(
                                            "Failed to start container via GraphQL mutation: {}",
                                            e
                                        );
                                        // Fall through to CLI
                                    }
                                }
                            }
                        } else {
                            anyhow::bail!("Container '{}' not found", container_name);
                        }
                    }
                    Err(e) => {
                        eprintln!("Failed to query containers via GraphQL: {}", e);
                        // Fall through to CLI
                    }
                }
            }
        }

        // Fall back to Docker CLI
        let ssh = self.ssh.as_ref().context("SSH client not available")?;
        let cmd = format!("docker start {}", container_name);
        let output = ssh.execute(&cmd)?;
        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            anyhow::bail!("Failed to start container {}: {}", container_name, stderr);
        }
        Ok(())
    }

    /// Stop a container by name
    pub async fn stop_container(&self, container_name: &str) -> Result<()> {
        #[cfg(feature = "generated-types")]
        if self.is_unraid {
            if let Some(ref client) = self.typed_client {
                // Get all containers to find the one by name
                match client.docker_query().await {
                    Ok(response) => {
                        // Find container by name
                        let container = response.data.containers.iter().find(|c| {
                            c.names.iter().any(|n| {
                                n == container_name
                                    || n.strip_prefix("/").unwrap_or(n) == container_name
                            })
                        });

                        if let Some(container) = container {
                            // Try to stop using GraphQL mutation with container ID
                            let mutation = format!(
                                r#"mutation StopContainer {{
                                    docker {{
                                        stop(id: "{}") {{
                                            id
                                            names
                                            state
                                        }}
                                    }}
                                }}"#,
                                container.id
                            );

                            // Use the stored raw client to send the custom mutation
                            if let Some(ref raw_client) = self.raw_client {
                                match raw_client.query::<serde_json::Value>(&mutation, None).await {
                                    Ok(_) => {
                                        // Verify it stopped
                                        tokio::time::sleep(tokio::time::Duration::from_millis(500))
                                            .await;
                                        if !self.is_container_running(container_name).await? {
                                            return Ok(());
                                        }
                                    }
                                    Err(e) => {
                                        eprintln!(
                                            "Failed to stop container via GraphQL mutation: {}",
                                            e
                                        );
                                        // Fall through to CLI
                                    }
                                }
                            }
                        } else {
                            anyhow::bail!("Container '{}' not found", container_name);
                        }
                    }
                    Err(e) => {
                        eprintln!("Failed to query containers via GraphQL: {}", e);
                        // Fall through to CLI
                    }
                }
            }
        }

        // Fall back to Docker CLI
        let ssh = self.ssh.as_ref().context("SSH client not available")?;
        let cmd = format!("docker stop {} 2>/dev/null || true", container_name);
        ssh.execute(&cmd)?;
        Ok(())
    }

    /// Remove a container
    pub async fn remove_container(&self, container_name: &str) -> Result<()> {
        // Docker CLI only for now (GraphQL might not have this)
        let ssh = self.ssh.as_ref().context("SSH client not available")?;
        let cmd = format!("docker rm {} 2>/dev/null || true", container_name);
        ssh.execute(&cmd)?;
        Ok(())
    }

    /// Stop and remove a container (convenience method)
    pub async fn stop_and_remove_container(&self, container_name: &str) -> Result<()> {
        let _ = self.stop_container(container_name).await; // Ignore errors if not running
        self.remove_container(container_name).await
    }

    /// Check if a container is running
    pub async fn is_container_running(&self, container_name: &str) -> Result<bool> {
        let ssh = self.ssh.as_ref().context("SSH client not available")?;
        let cmd = format!(
            "docker ps --filter name={} --format {{.Names}}",
            container_name
        );
        let output = ssh.execute(&cmd)?;
        let stdout = String::from_utf8_lossy(&output.stdout);
        Ok(stdout.trim() == container_name)
    }

    /// Deploy a container from a compose file
    /// Always uses docker compose CLI via SSH (compose file must be copied to server first)
    pub async fn compose_up(
        &self,
        compose_cmd: &crate::utils::docker::DockerComposeCommand,
        compose_file: &str,
        env_file: Option<&str>,
    ) -> Result<()> {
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
        if let Some(ref docker) = self.docker {
            docker.compose_down(compose_cmd, compose_file).await
        } else {
            anyhow::bail!("No container management method available")
        }
    }

    /// Remove a Docker network
    pub async fn remove_network(&self, network_name: &str) -> Result<()> {
        if let Some(ref docker) = self.docker {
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
}

/// Detect if a docker host is Unraid
pub fn is_unraid_docker_host(config: &Config, server_name: &str) -> bool {
    config.is_unraid(server_name)
}
