// AdGuard Home service module
pub mod detection;
pub mod dns;

pub use detection::auto_detect_adguard_home;
pub use dns::set_adguard_dns_via_api;

/// Service for managing AdGuard Home DNS configuration
pub struct AdGuardService;

impl AdGuardService {
    /// Auto-detect AdGuard Home instance
    pub async fn auto_detect_adguard_home() -> anyhow::Result<Option<(String, String, String)>> {
        detection::auto_detect_adguard_home().await
    }

    /// Configure DNS records via AdGuard Home API
    pub async fn set_adguard_dns_via_api(
        adguard_host: &str,
        username: &str,
        password: &str,
        config: &crate::config::Config,
        server_ips: &std::collections::HashMap<String, String>,
        domains: Option<&[String]>,
    ) -> anyhow::Result<()> {
        dns::set_adguard_dns_via_api(
            adguard_host,
            username,
            password,
            config,
            server_ips,
            domains,
        )
        .await
    }
}
