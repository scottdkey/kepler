use crate::config::Config;
use crate::services::unraid::graphql::UnraidGraphQLClient;
use anyhow::Result;
use url::Url;

/// Unraid service for managing Unraid servers
/// This service provides a high-level interface for interacting with Unraid servers
/// It uses GraphQL introspection to auto-generate service calls
pub struct UnraidService;

impl UnraidService {
    /// Create a new Unraid GraphQL client for a server
    /// Returns the raw GraphQL client (for internal use)
    pub fn create_client(config: &Config, server_name: &str) -> Result<UnraidGraphQLClient> {
        // Verify server exists first
        if !config.server_exists(server_name) {
            anyhow::bail!("Server {} is not configured", server_name);
        }

        let unraid_config = config.get_unraid_config(server_name)
            .ok_or_else(|| anyhow::anyhow!("Server {} is not configured as an Unraid server. Set {}_UNRAID_URL or ensure the server has a local/tailscale IP configured", server_name, server_name.to_uppercase()))?;

        // Determine the best URL to use
        // Prefer FQDN with HTTPS, then local IP, then Tailscale IP
        let server_url = if unraid_config.url.starts_with("http") {
            // If URL is explicitly configured, use it but ensure HTTPS
            let mut parsed_url = Url::parse(&unraid_config.url)?;
            // Convert HTTP to HTTPS (except localhost)
            if parsed_url.scheme() == "http"
                && !parsed_url.host_str().unwrap_or("").contains("localhost")
            {
                parsed_url.set_scheme("https").ok();
            }
            parsed_url.to_string()
        } else {
            // Try FQDN first (preferred for HTTPS with proper certificates)
            let fqdn = config.get_fqdn(server_name);
            format!("https://{}", fqdn)
        };

        UnraidGraphQLClient::from_server_url(&server_url, unraid_config.graphql_auth_token.clone())
    }

    /// Introspect the GraphQL schema for a server
    pub async fn introspect(config: &Config, server_name: &str) -> Result<serde_json::Value> {
        let client = Self::create_client(config, server_name)?;
        client.introspect().await
    }
}
