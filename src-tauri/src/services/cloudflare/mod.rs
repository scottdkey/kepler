// Cloudflare service module
pub mod api;
pub mod dns;
pub mod email;
pub mod setup;

pub use api::{get_cloudflare_token, get_zone_id};
pub use dns::{create_caddy_dns_records, create_dns_record};
pub use email::configure_email_forwarding;
pub use setup::setup_token;

/// Service for managing Cloudflare API tokens, DNS records, and email forwarding
pub struct CloudflareService;

impl CloudflareService {
    /// Setup Cloudflare API token by opening browser and storing in 1Password
    pub async fn setup_token() -> anyhow::Result<()> {
        setup::setup_token().await
    }

    /// Get Cloudflare API token from 1Password or environment variables
    pub fn get_cloudflare_token() -> Option<String> {
        api::get_cloudflare_token()
    }

    /// Get Cloudflare zone ID for a domain
    pub async fn get_zone_id(domain: &str, api_token: &str) -> anyhow::Result<String> {
        api::get_zone_id(domain, api_token).await
    }

    /// Configure email forwarding for a domain using Cloudflare Email Routing
    pub async fn configure_email_forwarding(
        domain: &str,
        forwarding_email: &str,
        api_token: &str,
    ) -> anyhow::Result<()> {
        email::configure_email_forwarding(domain, forwarding_email, api_token).await
    }

    /// Create or update a DNS A record in Cloudflare
    pub async fn create_dns_record(
        domain: &str,
        ip: &str,
        api_token: &str,
    ) -> anyhow::Result<bool> {
        dns::create_dns_record(domain, ip, api_token).await
    }

    /// Create DNS A records for all domains in the Caddyfile
    pub async fn create_caddy_dns_records(
        domains: &[String],
        caddy_ip: &str,
        api_token: &str,
    ) -> anyhow::Result<()> {
        dns::create_caddy_dns_records(domains, caddy_ip, api_token).await
    }
}
