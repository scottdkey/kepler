use anyhow::{Context, Result};
use colored::*;
use serde::{Deserialize, Serialize};
use serde_json::json;

/// Portainer API client
pub struct PortainerApiClient {
    base_url: String,
    api_key: String,
    is_jwt: bool, // Track if api_key is a JWT token (from username/password) or an API key
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PortainerEndpoint {
    #[serde(rename = "Id")]
    pub id: u64,
    #[serde(rename = "Name")]
    pub name: String,
    #[serde(rename = "URL")]
    pub url: String,
    #[serde(rename = "Type")]
    pub type_field: u8, // 1 = Docker, 2 = Agent
}

#[derive(Debug, Serialize, Deserialize)]
pub struct PortainerStack {
    #[serde(rename = "Id")]
    pub id: u64,
    #[serde(rename = "Name")]
    pub name: String,
    #[serde(rename = "EndpointID")]
    pub endpoint_id: u64,
    #[serde(rename = "StackFileContent")]
    pub stack_file_content: String,
}

impl PortainerApiClient {
    /// Helper method to add the appropriate authentication header
    /// JWT tokens use Authorization: Bearer, API keys use X-API-Key
    fn add_auth_header(&self, request: reqwest::RequestBuilder) -> reqwest::RequestBuilder {
        let api_key = self.api_key.trim();
        if self.is_jwt {
            let header_value = format!("Bearer {}", api_key);
            eprintln!(
                "{}",
                format!(
                    "  [DEBUG] Using JWT token, header: Authorization: Bearer {}...",
                    &api_key.chars().take(20).collect::<String>()
                )
                .cyan()
            );
            request.header("Authorization", header_value)
        } else {
            eprintln!(
                "{}",
                format!(
                    "  [DEBUG] Using API key, header: X-API-Key: {}...",
                    &api_key.chars().take(20).collect::<String>()
                )
                .cyan()
            );
            request.header("X-API-Key", api_key)
        }
    }

    /// Get the base URL
    pub fn base_url(&self) -> &str {
        &self.base_url
    }

    /// Get the API key (for use in Docker proxy requests)
    pub fn api_key(&self) -> &str {
        &self.api_key
    }

    /// Check if using JWT authentication
    pub fn is_jwt(&self) -> bool {
        self.is_jwt
    }

    /// Create a new Portainer API client with an API key
    pub async fn new(base_url: &str, api_key: &str) -> Result<Self> {
        Self::new_with_credentials(base_url, api_key, None, None).await
    }

    /// Create a new Portainer API client with optional username/password for JWT authentication
    /// If username/password are provided, this will authenticate and get a JWT token
    /// Otherwise, it will use the provided API key
    pub async fn new_with_credentials(
        base_url: &str,
        api_key: &str,
        username: Option<&str>,
        password: Option<&str>,
    ) -> Result<Self> {
        // Normalize URL - ensure it has protocol and port
        let normalized_url = if base_url.starts_with("http://") || base_url.starts_with("https://")
        {
            base_url.to_string()
        } else {
            // Assume http if no protocol specified
            format!("http://{}", base_url)
        };

        // Add port 9000 if no port is specified
        let final_url = if normalized_url.contains(':') && normalized_url.matches(':').count() > 1 {
            // Already has a port (http://host:port or https://host:port)
            normalized_url.trim_end_matches('/').to_string()
        } else {
            // No port specified, add default port 9000
            format!("{}:9000", normalized_url.trim_end_matches('/'))
        };

        // If username/password are provided, try to authenticate and get JWT
        // Otherwise, fall back to using the API key
        let final_api_key = if let (Some(user), Some(pass)) = (username, password) {
            println!("  Attempting to authenticate with username/password to get JWT...");
            let mut temp_client = Self {
                base_url: final_url.clone(),
                api_key: String::new(),
                is_jwt: false,
            };
            match temp_client.authenticate(user, pass).await {
                Ok(jwt) => {
                    println!("  ✓ Successfully obtained JWT token via username/password");
                    jwt
                }
                Err(e) => {
                    println!("  ⚠ Username/password authentication failed: {}", e);
                    // Fall back to API key if provided
                    if !api_key.trim().is_empty() {
                        println!("  Falling back to API key authentication");
                        api_key.trim().to_string()
                    } else {
                        anyhow::bail!(
                            "Username/password authentication failed and no API key provided: {}",
                            e
                        );
                    }
                }
            }
        } else {
            // No username/password, use API key
            api_key.trim().to_string()
        };

        // Determine if the final key is a JWT (from username/password auth) or an API key
        // JWT tokens are typically longer and have 3 parts separated by dots (header.payload.signature)
        let is_jwt = final_api_key.contains('.') && final_api_key.matches('.').count() >= 2;

        Ok(Self {
            base_url: final_url,
            api_key: final_api_key,
            is_jwt,
        })
    }

    /// Create a new Portainer API client and authenticate with username/password if provided
    pub async fn new_and_authenticate(
        base_url: &str,
        api_key: Option<&str>,
        username: Option<&str>,
        password: Option<&str>,
    ) -> Result<Self> {
        // new_with_credentials will try username/password first (if provided), then fall back to API key
        // This handles all authentication scenarios in one place
        Self::new_with_credentials(base_url, api_key.unwrap_or(""), username, password)
            .await
            .context("Failed to create Portainer client with credentials")
    }

    /// Authenticate with username/password and get JWT token
    pub async fn authenticate(&mut self, username: &str, password: &str) -> Result<String> {
        let client = reqwest::Client::new();

        // Log authentication attempt details
        eprintln!("{}", "  [DEBUG] Authentication Details:".cyan());
        eprintln!("{}", format!("    Base URL: {}", self.base_url).cyan());
        eprintln!("{}", format!("    Username: {}", username).cyan());
        eprintln!(
            "{}",
            format!(
                "    Password: {} (hidden)",
                if password.is_empty() { "empty" } else { "***" }
            )
            .cyan()
        );

        let auth_body = json!({
            "Username": username,
            "Password": password
        });
        eprintln!(
            "{}",
            format!("    Request Body: {}", serde_json::to_string(&auth_body)?).cyan()
        );

        // Try the admin init endpoint first (for initial setup)
        let init_url = format!("{}/api/users/admin/init", self.base_url);
        eprintln!(
            "{}",
            format!("    Trying endpoint: POST {}", init_url).cyan()
        );

        let init_response = client.post(&init_url).json(&auth_body).send().await;

        // If init endpoint works, use it; otherwise try the regular auth endpoint
        let response = if let Ok(resp) = init_response {
            let status = resp.status();
            eprintln!(
                "{}",
                format!(
                    "    Init endpoint response: {} {}",
                    status.as_u16(),
                    status.as_str()
                )
                .cyan()
            );

            if status.is_success() {
                resp
            } else {
                // Try regular auth endpoint
                let auth_url = format!("{}/api/auth", self.base_url);
                eprintln!(
                    "{}",
                    format!("    Trying endpoint: POST {}", auth_url).cyan()
                );

                let auth_resp = client
                    .post(&auth_url)
                    .json(&auth_body)
                    .send()
                    .await
                    .context("Failed to authenticate with Portainer")?;

                let auth_status = auth_resp.status();
                eprintln!(
                    "{}",
                    format!(
                        "    Auth endpoint response: {} {}",
                        auth_status.as_u16(),
                        auth_status.as_str()
                    )
                    .cyan()
                );
                auth_resp
            }
        } else {
            // Init endpoint failed, try regular auth endpoint
            let auth_url = format!("{}/api/auth", self.base_url);
            eprintln!(
                "{}",
                format!("    Init endpoint failed, trying: POST {}", auth_url).cyan()
            );

            let auth_resp = client
                .post(&auth_url)
                .json(&auth_body)
                .send()
                .await
                .context("Failed to authenticate with Portainer")?;

            let auth_status = auth_resp.status();
            eprintln!(
                "{}",
                format!(
                    "    Auth endpoint response: {} {}",
                    auth_status.as_u16(),
                    auth_status.as_str()
                )
                .cyan()
            );
            auth_resp
        };

        let auth_status = response.status();
        if !auth_status.is_success() {
            let error_text = response.text().await.unwrap_or_default();
            eprintln!(
                "{}",
                format!("    Error response body: {}", error_text).red()
            );
            anyhow::bail!(
                "Portainer authentication failed: {} - {}",
                auth_status,
                error_text
            );
        }

        let auth_response: serde_json::Value = response
            .json()
            .await
            .context("Failed to parse authentication response")?;

        eprintln!(
            "{}",
            format!(
                "    Response body: {}",
                serde_json::to_string(&auth_response)?
            )
            .cyan()
        );

        if let Some(jwt) = auth_response.get("jwt").and_then(|v| v.as_str()) {
            eprintln!(
                "{}",
                format!("    ✓ JWT token obtained (length: {})", jwt.len()).green()
            );
            self.api_key = jwt.to_string();
            self.is_jwt = true; // Mark as JWT token
            Ok(jwt.to_string())
        } else {
            eprintln!("{}", "    ✗ No JWT token in response".red());
            anyhow::bail!(
                "No JWT token in authentication response. Response: {}",
                serde_json::to_string(&auth_response)?
            );
        }
    }

    /// List all endpoints (environments)
    pub async fn list_endpoints(&self) -> Result<Vec<PortainerEndpoint>> {
        let client = reqwest::Client::new();

        // Ensure API key is not empty
        let api_key = self.api_key.trim();
        if api_key.is_empty() {
            anyhow::bail!(
                "Portainer API key is empty. Please set PORTAINER_API_KEY in your 1Password item."
            );
        }

        let url = format!("{}/api/endpoints", self.base_url);

        let response = self
            .add_auth_header(client.get(&url))
            .send()
            .await
            .with_context(|| format!("Failed to connect to Portainer API at {}", url))?;

        let status = response.status();
        if !status.is_success() {
            let error_text = response.text().await.unwrap_or_default();

            // Log detailed error for debugging
            eprintln!("{}", "  Portainer API Error Details:".red());
            eprintln!("{}", format!("    URL: {}", url).yellow());
            eprintln!(
                "{}",
                format!("    Status: {} {}", status.as_u16(), status.as_str()).yellow()
            );
            eprintln!("{}", format!("    Response: {}", error_text).yellow());
            eprintln!(
                "{}",
                format!(
                    "    {} (first 10 chars): {}...",
                    if self.is_jwt { "JWT Token" } else { "API Key" },
                    &api_key.chars().take(10).collect::<String>()
                )
                .yellow()
            );

            if status == 401 {
                anyhow::bail!(
                    "Portainer API authentication failed (401 Unauthorized). The API key may be invalid or expired.\n\
                    \n\
                    To fix this:\n\
                    1. Create a new Access Token in Portainer UI:\n\
                       - Log in to Portainer\n\
                       - Click your username (top-right) > My account\n\
                       - Scroll to 'Access tokens' section\n\
                       - Click 'Add access token' and copy the token\n\
                    2. Update PORTAINER_API_KEY in 1Password with the new access token:\n\
                       - Run: op item edit automations/homelab-env --field label=PORTAINER_API_KEY,value=<your-new-token>\n\
                    \n\
                    OR run 'kepler setup-portainer' to authenticate and get a fresh JWT token (temporary).\n\
                    \n\
                    Current URL: {}\n\
                    Status: {}",
                    self.base_url,
                    status
                );
            }
            anyhow::bail!(
                "Failed to list endpoints: {} - {}. URL: {}",
                status,
                error_text,
                self.base_url
            );
        }

        // Get response text
        let response_text = response
            .text()
            .await
            .context("Failed to read response body")?;

        // Parse JSON response
        let endpoints: Vec<PortainerEndpoint> =
            serde_json::from_str(&response_text).with_context(|| {
                format!(
                    "Failed to parse endpoints response. Response was: {}",
                    &response_text.chars().take(500).collect::<String>()
                )
            })?;

        Ok(endpoints)
    }

    /// Find endpoint by name, URL, or IP address
    pub async fn find_endpoint(
        &self,
        name_or_url_or_ip: &str,
    ) -> Result<Option<PortainerEndpoint>> {
        let endpoints = self.list_endpoints().await
            .with_context(|| format!("Failed to list Portainer endpoints. Check that PORTAINER_URL ({}) and PORTAINER_API_KEY are correct. The API key should be an Access Token from Portainer UI (not a JWT).", self.base_url))?;

        // If only one endpoint exists, use it automatically
        if endpoints.len() == 1 {
            return Ok(Some(endpoints[0].clone()));
        }

        // Try exact match first
        if let Some(endpoint) = endpoints.iter().find(|e| {
            e.name.to_lowercase() == name_or_url_or_ip.to_lowercase()
                || e.url.contains(name_or_url_or_ip)
                || e.name
                    .to_lowercase()
                    .contains(&name_or_url_or_ip.to_lowercase())
        }) {
            return Ok(Some(endpoint.clone()));
        }

        // Try partial match (case-insensitive)
        if let Some(endpoint) = endpoints.iter().find(|e| {
            e.name
                .to_lowercase()
                .contains(&name_or_url_or_ip.to_lowercase())
                || name_or_url_or_ip
                    .to_lowercase()
                    .contains(&e.name.to_lowercase())
        }) {
            return Ok(Some(endpoint.clone()));
        }

        // Try matching by IP address (extract IP from name_or_url_or_ip if it looks like an IP)
        if name_or_url_or_ip.contains('.') && name_or_url_or_ip.split('.').count() == 4 {
            // Looks like an IP address
            if let Some(endpoint) = endpoints.iter().find(|e| e.url.contains(name_or_url_or_ip)) {
                return Ok(Some(endpoint.clone()));
            }
        }

        Ok(None)
    }

    /// List all endpoint names for debugging
    pub async fn list_endpoint_names(&self) -> Result<Vec<String>> {
        let endpoints = self.list_endpoints().await?;
        Ok(endpoints.into_iter().map(|e| e.name).collect())
    }

    /// Deploy a stack from compose file
    pub async fn deploy_stack(
        &self,
        endpoint_id: u64,
        stack_name: &str,
        compose_content: &str,
    ) -> Result<u64> {
        let client = reqwest::Client::new();

        // Check if stack already exists
        let stacks_response = self
            .add_auth_header(client.get(&format!(
                "{}/api/stacks?filters={{\"EndpointID\":{}}}",
                self.base_url, endpoint_id
            )))
            .send()
            .await
            .context("Failed to list stacks")?;

        if stacks_response.status().is_success() {
            let stacks: Vec<PortainerStack> = stacks_response
                .json()
                .await
                .context("Failed to parse stacks response")?;

            if let Some(existing_stack) = stacks.iter().find(|s| s.name == stack_name) {
                // Update existing stack
                let update_response = self
                    .add_auth_header(client.put(&format!(
                        "{}/api/stacks/{}",
                        self.base_url, existing_stack.id
                    )))
                    .query(&[("endpointId", endpoint_id.to_string())])
                    .json(&json!({
                        "StackFileContent": compose_content,
                        "Prune": true
                    }))
                    .send()
                    .await
                    .context("Failed to update stack")?;

                let update_status = update_response.status();
                if !update_status.is_success() {
                    let error_text = update_response.text().await.unwrap_or_default();

                    // Log detailed error for debugging
                    eprintln!("{}", "  Portainer Stack Update Error:".red());
                    eprintln!("{}", format!("    Endpoint ID: {}", endpoint_id).yellow());
                    eprintln!(
                        "{}",
                        format!("    Stack ID: {}", existing_stack.id).yellow()
                    );
                    eprintln!("{}", format!("    Stack Name: {}", stack_name).yellow());
                    eprintln!(
                        "{}",
                        format!(
                            "    Status: {} {}",
                            update_status.as_u16(),
                            update_status.as_str()
                        )
                        .yellow()
                    );
                    eprintln!("{}", format!("    Error: {}", error_text).yellow());

                    anyhow::bail!(
                        "Failed to update stack {} on endpoint {}: {} - {}",
                        existing_stack.id,
                        endpoint_id,
                        update_status,
                        error_text
                    );
                }

                return Ok(existing_stack.id);
            }
        }

        // Create new stack
        // According to Portainer API documentation, stacks are created via POST /api/stacks
        // with query parameters: method, type, and endpointId
        let api_key = self.api_key.trim();

        // Try the standard Portainer API format
        let url = format!("{}/api/stacks", self.base_url);

        let request_body = json!({
            "Name": stack_name,
            "StackFileContent": compose_content,
            "Env": []
        });

        eprintln!("{}", "  [DEBUG] Stack Deployment Request:".cyan());
        eprintln!("{}", format!("    Base URL: {}", self.base_url).cyan());
        eprintln!("{}", format!("    Endpoint: POST {}", url).cyan());
        eprintln!("{}", format!("    Endpoint ID: {}", endpoint_id).cyan());
        eprintln!("{}", format!("    Stack Name: {}", stack_name).cyan());
        eprintln!(
            "{}",
            format!(
                "    Query params: method=string, type=1, endpointId={}",
                endpoint_id
            )
            .cyan()
        );
        eprintln!(
            "{}",
            format!(
                "    Request body: {}",
                serde_json::to_string(&request_body)?
            )
            .cyan()
        );
        eprintln!(
            "{}",
            format!(
                "    Auth type: {}",
                if self.is_jwt {
                    "JWT (Authorization: Bearer)"
                } else {
                    "API Key (X-API-Key)"
                }
            )
            .cyan()
        );
        eprintln!(
            "{}",
            format!(
                "    Auth value: {}...",
                &api_key.chars().take(50).collect::<String>()
            )
            .cyan()
        );

        // Build request with proper authentication
        let mut request = client.post(&url).header("Content-Type", "application/json");

        // Add authentication header (JWT uses Bearer, API keys use X-API-Key)
        if self.is_jwt {
            let bearer_token = format!("Bearer {}", api_key);
            eprintln!(
                "{}",
                format!(
                    "    Setting header: Authorization: Bearer {}...",
                    &api_key.chars().take(30).collect::<String>()
                )
                .cyan()
            );
            request = request.header("Authorization", bearer_token);
        } else {
            eprintln!(
                "{}",
                format!(
                    "    Setting header: X-API-Key: {}...",
                    &api_key.chars().take(30).collect::<String>()
                )
                .cyan()
            );
            request = request.header("X-API-Key", api_key);
        }

        // Add query parameters and body
        let response = request
            .query(&[
                ("method", "string"),
                ("type", "1"), // 1 = Docker Compose, 2 = Docker Swarm
                ("endpointId", &endpoint_id.to_string()),
            ])
            .json(&request_body)
            .send()
            .await
            .with_context(|| format!("Failed to create stack at {} (Portainer API)", url))?;

        let status = response.status();
        let response_headers = response.headers().clone();
        eprintln!(
            "{}",
            format!(
                "    Response status: {} {}",
                status.as_u16(),
                status.as_str()
            )
            .cyan()
        );

        if !status.is_success() {
            let error_text = response.text().await.unwrap_or_default();

            // Log detailed error for debugging
            eprintln!("{}", "  [DEBUG] Stack Deployment Error Response:".red());
            eprintln!(
                "{}",
                format!("    Status: {} {}", status.as_u16(), status.as_str()).yellow()
            );
            eprintln!("{}", format!("    Error body: {}", error_text).yellow());
            eprintln!("{}", "    Response headers:".yellow());
            for (name, value) in response_headers.iter() {
                eprintln!("{}", format!("      {}: {:?}", name, value).yellow());
            }

            // Try alternative endpoint format if 405 error
            if status.as_u16() == 405 {
                eprintln!(
                    "{}",
                    "  [DEBUG] 405 Method Not Allowed - trying alternative endpoint format..."
                        .yellow()
                );

                // Try without query params, put endpointId in body
                let alt_url = format!("{}/api/stacks", self.base_url);
                let alt_body = json!({
                    "Name": stack_name,
                    "StackFileContent": compose_content,
                    "Env": [],
                    "EndpointID": endpoint_id,
                    "Type": 1
                });

                eprintln!(
                    "{}",
                    format!("    Trying alternative: POST {}", alt_url).cyan()
                );
                eprintln!(
                    "{}",
                    format!(
                        "    Body with EndpointID: {}",
                        serde_json::to_string(&alt_body)?
                    )
                    .cyan()
                );

                let alt_response = self
                    .add_auth_header(client.post(&alt_url))
                    .header("Content-Type", "application/json")
                    .json(&alt_body)
                    .send()
                    .await;

                if let Ok(alt_resp) = alt_response {
                    let alt_status = alt_resp.status();
                    eprintln!(
                        "{}",
                        format!(
                            "    Alternative response: {} {}",
                            alt_status.as_u16(),
                            alt_status.as_str()
                        )
                        .cyan()
                    );

                    if alt_status.is_success() {
                        let stack: PortainerStack = alt_resp
                            .json()
                            .await
                            .context("Failed to parse stack creation response")?;
                        eprintln!("{}", "    ✓ Alternative endpoint format worked!".green());
                        return Ok(stack.id);
                    } else {
                        let alt_error = alt_resp.text().await.unwrap_or_default();
                        eprintln!(
                            "{}",
                            format!("    Alternative also failed: {}", alt_error).red()
                        );
                    }
                }

                anyhow::bail!(
                    "Failed to create stack on endpoint {}: {} - {}\n\
                    \n\
                    Tried both endpoint formats:\n\
                    1. POST /api/stacks?method=string&type=1&endpointId={} (with EndpointID in query)\n\
                    2. POST /api/stacks (with EndpointID in body)\n\
                    \n\
                    Both returned 405 Method Not Allowed.\n\
                    Please check:\n\
                    - Portainer version and API documentation\n\
                    - Correct endpoint format for your Portainer version\n\
                    - API key permissions\n\
                    \n\
                    Response: {}",
                    endpoint_id,
                    status,
                    error_text,
                    endpoint_id,
                    error_text
                );
            }

            anyhow::bail!(
                "Failed to create stack on endpoint {}: {} - {}\n\
                \n\
                Request details:\n\
                - URL: {}\n\
                - Method: POST\n\
                - Query: method=string&type=1&endpointId={}\n\
                - Auth: {} ({}...)\n\
                \n\
                Check:\n\
                1. API key permissions\n\
                2. Portainer version compatibility\n\
                3. Server/reverse proxy configuration\n\
                4. Portainer logs for details",
                endpoint_id,
                status,
                error_text,
                url,
                endpoint_id,
                if self.is_jwt { "JWT" } else { "API Key" },
                &api_key.chars().take(20).collect::<String>()
            );
        }

        let stack: PortainerStack = response
            .json()
            .await
            .context("Failed to parse stack creation response")?;

        Ok(stack.id)
    }

    /// Delete a Portainer stack
    pub async fn delete_stack(&self, stack_id: u64, endpoint_id: u64) -> Result<()> {
        let client = reqwest::Client::new();
        let api_key = self.api_key.trim();

        let url = format!("{}/api/stacks/{}", self.base_url, stack_id);
        let response = self
            .add_auth_header(client.delete(&url))
            .query(&[("endpointId", endpoint_id.to_string())])
            .send()
            .await
            .context("Failed to delete stack")?;

        let status = response.status();
        if !status.is_success() {
            let error_text = response.text().await.unwrap_or_default();
            eprintln!(
                "{}",
                format!(
                    "    {} (first 10 chars): {}...",
                    if self.is_jwt { "JWT Token" } else { "API Key" },
                    &api_key.chars().take(10).collect::<String>()
                )
                .yellow()
            );
            anyhow::bail!(
                "Failed to delete stack {} on endpoint {}: {} - {}",
                stack_id,
                endpoint_id,
                status,
                error_text
            );
        }

        Ok(())
    }

    /// Find and delete a stack by name
    pub async fn delete_stack_by_name(&self, stack_name: &str, endpoint_id: u64) -> Result<()> {
        let stacks = self.list_stacks(endpoint_id).await?;

        if let Some(stack) = stacks.iter().find(|s| s.name == stack_name) {
            self.delete_stack(stack.id, endpoint_id).await?;
            Ok(())
        } else {
            anyhow::bail!(
                "Stack '{}' not found on endpoint {}",
                stack_name,
                endpoint_id
            );
        }
    }

    /// List all stacks for an endpoint
    pub async fn list_stacks(&self, endpoint_id: u64) -> Result<Vec<PortainerStack>> {
        let client = reqwest::Client::new();
        let api_key = self.api_key.trim();

        let url = format!(
            "{}/api/stacks?filters={{\"EndpointID\":{}}}",
            self.base_url, endpoint_id
        );
        let response = self
            .add_auth_header(client.get(&url))
            .send()
            .await
            .context("Failed to list stacks")?;

        let status = response.status();
        if !status.is_success() {
            let error_text = response.text().await.unwrap_or_default();
            eprintln!(
                "{}",
                format!(
                    "    {} (first 10 chars): {}...",
                    if self.is_jwt { "JWT Token" } else { "API Key" },
                    &api_key.chars().take(10).collect::<String>()
                )
                .yellow()
            );
            anyhow::bail!("Failed to list stacks: {} - {}", status, error_text);
        }

        let stacks: Vec<PortainerStack> = response
            .json()
            .await
            .context("Failed to parse stacks response")?;

        Ok(stacks)
    }

    /// Get a specific stack by ID
    pub async fn get_stack(&self, stack_id: u64, endpoint_id: u64) -> Result<PortainerStack> {
        let client = reqwest::Client::new();
        let api_key = self.api_key.trim();

        let url = format!("{}/api/stacks/{}", self.base_url, stack_id);
        let response = self
            .add_auth_header(client.get(&url))
            .query(&[("endpointId", endpoint_id.to_string())])
            .send()
            .await
            .context("Failed to get stack")?;

        let status = response.status();
        if !status.is_success() {
            let error_text = response.text().await.unwrap_or_default();
            eprintln!(
                "{}",
                format!(
                    "    {} (first 10 chars): {}...",
                    if self.is_jwt { "JWT Token" } else { "API Key" },
                    &api_key.chars().take(10).collect::<String>()
                )
                .yellow()
            );
            anyhow::bail!(
                "Failed to get stack {}: {} - {}",
                stack_id,
                status,
                error_text
            );
        }

        let stack: PortainerStack = response
            .json()
            .await
            .context("Failed to parse stack response")?;

        Ok(stack)
    }

    /// Get a stack by name
    pub async fn get_stack_by_name(
        &self,
        stack_name: &str,
        endpoint_id: u64,
    ) -> Result<Option<PortainerStack>> {
        let stacks = self.list_stacks(endpoint_id).await?;
        Ok(stacks.into_iter().find(|s| s.name == stack_name))
    }
}
