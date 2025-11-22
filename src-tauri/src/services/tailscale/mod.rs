pub mod api;
pub mod dns;
pub mod setup;

use crate::config::Config;

/// Service for managing Tailscale API tokens and DNS records
pub struct TailscaleService;

impl TailscaleService {
    /// Setup Tailscale API token by opening browser and storing in 1Password
    pub async fn setup_token() -> anyhow::Result<()> {
        setup::setup_token().await
    }

    /// Get Tailscale IP for a device by hostname
    pub async fn get_device_ip(
        config: &Config,
        hostname: &str,
        api_key: &str,
    ) -> anyhow::Result<Option<String>> {
        api::get_device_ip(&config.tailscale_api_url, hostname, api_key).await
    }

    /// Create or update a DNS A record in Tailscale
    pub async fn create_dns_record(
        config: &Config,
        domain: &str,
        ip: &str,
        api_key: &str,
    ) -> anyhow::Result<bool> {
        dns::create_dns_record(&config.tailscale_api_url, domain, ip, api_key).await
    }

    /// Create DNS A records for all domains in the Caddyfile
    pub async fn create_caddy_dns_records(
        config: &Config,
        domains: &[String],
        caddy_server: &str,
        api_key: &str,
    ) -> anyhow::Result<()> {
        dns::create_caddy_dns_records(&config.tailscale_api_url, domains, caddy_server, api_key)
            .await
    }
}
