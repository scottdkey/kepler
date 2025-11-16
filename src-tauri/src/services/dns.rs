use anyhow::Result;
use colored::*;
use crate::config::Config;
use std::collections::HashMap;
use std::io::{self, Write};
use std::process::Command;

/// DNS service for managing DNS configuration
pub struct DnsService;

impl DnsService {

    /// Auto-detect AdGuard Home instance
    pub async fn auto_detect_adguard_home() -> Result<Option<(String, String, String)>> {
        Self::auto_detect_adguard_home_impl().await
    }


    // Private implementation methods

    /// Check if Tailscale is currently active/connected
    pub fn is_tailscale_active() -> bool {
        // Check if tailscale command exists and is connected
        let output = Command::new("tailscale")
            .arg("status")
            .arg("--json")
            .output();
        
        if let Ok(output) = output {
            if output.status.success() {
                // Try to parse JSON to see if connected
                if let Ok(json) = serde_json::from_slice::<serde_json::Value>(&output.stdout) {
                    // Check if we have a self node (means Tailscale is active)
                    if json.get("Self").is_some() {
                        return true;
                    }
                }
            }
        }
        
        // Fallback: Check if tailscale IP command works
        let output = Command::new("tailscale")
            .arg("ip")
            .arg("-4")
            .output();
        
        if let Ok(output) = output {
            if output.status.success() {
                let ip = String::from_utf8_lossy(&output.stdout).trim().to_string();
                // Tailscale IPs start with 100.
                return ip.starts_with("100.");
            }
        }
        
        false
    }


    async fn try_resolve_tailscale_machine(hostname: &str) -> Result<Option<String>> {
        // Try getent (Linux) or host (macOS/Unix)
        let mut cmd = if cfg!(target_os = "macos") || cfg!(target_os = "linux") {
            let mut c = Command::new("host");
            c.arg(hostname);
            c
        } else {
            let mut c = Command::new("getent");
            c.arg("hosts").arg(hostname);
            c
        };
        
        let output = cmd.output();
        
        if let Ok(output) = output {
            if output.status.success() {
                let stdout = String::from_utf8_lossy(&output.stdout);
                // Parse output - host command format: "hostname has address 100.x.x.x"
                for line in stdout.lines() {
                    if line.contains("has address") {
                        if let Some(ip) = line.split_whitespace().last() {
                            if ip.starts_with("100.") {
                                return Ok(Some(ip.to_string()));
                            }
                        }
                    } else if let Some(ip) = line.split_whitespace().next() {
                        // getent format: "100.x.x.x hostname"
                        if ip.starts_with("100.") {
                            return Ok(Some(ip.to_string()));
                        }
                    }
                }
            }
        }
        Ok(None)
    }


    /// Auto-detect AdGuard Home URL and prompt for credentials
    /// Resolve AdGuard's Tailscale IP if using Tailnet network
    async fn resolve_adguard_tailscale_ip(adguard_host: &str) -> Option<String> {
        // Extract hostname/IP from URL
        let host = adguard_host
            .replace("http://", "")
            .replace("https://", "")
            .split(':')
            .next()
            .unwrap_or(adguard_host)
            .to_string();
        
        // Try to resolve via Tailscale
        if let Ok(Some(ip)) = Self::try_resolve_tailscale_machine(&host).await {
            if ip.starts_with("100.") {
                return Some(ip);
            }
        }
        
        None
    }

    async fn auto_detect_adguard_home_impl() -> Result<Option<(String, String, String)>> {
        use tokio::time::{timeout, Duration};
        use reqwest::Client;
        
        println!("{}", "  Discovering AdGuard Home...".yellow());
        
        // 1. Get DNS server IP (often AdGuard Home)
        let mut candidate_urls = Vec::new();
        
        // Check system DNS settings
        if cfg!(target_os = "macos") {
            let output = Command::new("scutil")
                .arg("--dns")
                .output();
            
            if let Ok(output) = output {
                let stdout = String::from_utf8_lossy(&output.stdout);
                for line in stdout.lines() {
                    if line.contains("nameserver[0]") {
                        if let Some(ip) = line.split_whitespace().last() {
                            if ip.parse::<std::net::IpAddr>().is_ok() {
                                // Try common ports
                                candidate_urls.push(format!("http://{}:3000", ip));
                                candidate_urls.push(format!("http://{}:80", ip));
                                candidate_urls.push(format!("http://{}:8080", ip));
                            }
                        }
                    }
                }
            }
        }
        
        // 2. Get default gateway (router IP, often where AdGuard Home runs)
        let gateway_output = if cfg!(target_os = "macos") {
            Command::new("sh")
                .arg("-c")
                .arg("netstat -rn | grep default")
                .output()
        } else {
            Command::new("sh")
                .arg("-c")
                .arg("ip route | grep default")
                .output()
        };
        
        if let Ok(output) = gateway_output {
            let stdout = String::from_utf8_lossy(&output.stdout);
            for line in stdout.lines() {
                let parts: Vec<&str> = line.split_whitespace().collect();
                if parts.len() >= 2 {
                    if let Some(ip) = parts.get(1) {
                        if ip.parse::<std::net::IpAddr>().is_ok() {
                            candidate_urls.push(format!("http://{}:80", ip));  // Port 80 first
                            candidate_urls.push(format!("http://{}:3000", ip));
                            candidate_urls.push(format!("http://{}:8080", ip));
                        }
                    }
                }
            }
        }
        
        // 3. Add common router IPs (check port 80 first, then 3000)
        let common_ips = vec!["192.168.1.1", "192.168.0.1", "10.0.0.1", "10.10.10.1", "172.16.0.1"];
        for ip in common_ips {
            candidate_urls.push(format!("http://{}:80", ip));  // Port 80 first (most common)
            candidate_urls.push(format!("http://{}:3000", ip));
        }
        
        // Remove duplicates
        candidate_urls.sort();
        candidate_urls.dedup();
        
        if candidate_urls.is_empty() {
            return Ok(None);
        }
        
        println!("{}", format!("  Found {} potential AdGuard Home URLs to test...", candidate_urls.len()).yellow());
        
        // 4. Test connectivity to each URL
        let client = Client::builder()
            .timeout(Duration::from_secs(3))
            .danger_accept_invalid_certs(true)
            .build()?;
        
        let mut working_urls = Vec::new();
        
        for url in &candidate_urls {
            let test_url = format!("{}/control/status", url);
            match timeout(Duration::from_secs(2), client.get(&test_url).send()).await {
                Ok(Ok(response)) if response.status().is_success() => {
                    println!("{}", format!("  ✓ Found AdGuard Home at: {}", url).green());
                    working_urls.push(url.clone());
                }
                _ => {
                    // Try the login endpoint as fallback
                    let login_url = format!("{}/control/login", url);
                    match timeout(Duration::from_secs(2), client.get(&login_url).send()).await {
                        Ok(Ok(response)) if response.status().is_success() || response.status().as_u16() == 405 => {
                            println!("{}", format!("  ✓ Found AdGuard Home at: {}", url).green());
                            working_urls.push(url.clone());
                        }
                        _ => {}
                    }
                }
            }
        }
        
        if working_urls.is_empty() {
            println!("{}", "  No AdGuard Home instances found automatically.".yellow());
            return Ok(None);
        }
        
        // 5. If multiple found, let user choose
        let selected_url = if working_urls.len() == 1 {
            working_urls[0].clone()
        } else {
            println!();
            println!("{}", "Multiple AdGuard Home instances found:".yellow());
            for (i, url) in working_urls.iter().enumerate() {
                println!("  {}. {}", i + 1, url);
            }
            print!("Select AdGuard Home URL (1-{}): ", working_urls.len());
            io::stdout().flush()?;
            let mut input = String::new();
            io::stdin().read_line(&mut input)?;
            let choice: usize = input.trim().parse().unwrap_or(1);
            if choice > 0 && choice <= working_urls.len() {
                working_urls[choice - 1].clone()
            } else {
                working_urls[0].clone()
            }
        };
        
        // 6. Prompt for credentials
        println!();
        println!("{}", format!("AdGuard Home detected at: {}", selected_url).cyan());
        println!("{}", "Please provide your AdGuard Home credentials:".yellow());
        
        print!("Username [admin]: ");
        io::stdout().flush()?;
        let mut username = String::new();
        io::stdin().read_line(&mut username)?;
        let username = username.trim();
        let username = if username.is_empty() { "admin" } else { username }.to_string();
        
        print!("Password: ");
        io::stdout().flush()?;
        let password = rpassword::read_password()?;
        
        // 7. Test credentials
        println!("{}", "  Testing credentials...".yellow());
        let test_client = Client::builder()
            .timeout(Duration::from_secs(5))
            .danger_accept_invalid_certs(true)
            .build()?;
        
        let auth_url = format!("{}/control/login", selected_url);
        let auth_body = serde_json::json!({
            "name": username,
            "password": password
        });
        
        match timeout(Duration::from_secs(5), test_client.post(&auth_url).json(&auth_body).send()).await {
            Ok(Ok(response)) if response.status().is_success() => {
                println!("{}", "  ✓ Credentials verified".green());
                Ok(Some((selected_url, username, password)))
            }
            Ok(Ok(response)) => {
                println!("{}", format!("  ⚠ Authentication failed: {}", response.status()).yellow());
                Ok(None)
            }
            Err(e) => {
                println!("{}", format!("  ⚠ Connection error: {}", e).yellow());
                Ok(None)
            }
            _ => Ok(None)
        }
    }

    /// Configure DNS records via AdGuard Home API
    /// This is for LOCAL network DNS, so we should use local IPs (e.g., 10.10.10.130)
    pub async fn set_adguard_dns_via_api(
        adguard_host: &str,
        username: &str,
        password: &str,
        config: &Config,
        server_ips: &HashMap<String, String>,
    ) -> Result<()> {
        // For AdGuard Home (local network), we want to use LOCAL IPs, not Tailscale IPs
        let mut local_ips = HashMap::new();
        
        for server in &config.servers {
            // Try to get local IP from env var (e.g., MAPLE_LOCAL_IP, WILLOW_LOCAL_IP)
            let local_ip_env = format!("{}_LOCAL_IP", server.to_uppercase());
            if let Ok(local_ip) = std::env::var(&local_ip_env) {
                local_ips.insert(server.clone(), local_ip);
            } else if let Some(provided_ip) = server_ips.get(server) {
                // Check if the provided IP is already a local IP (10.x, 192.168.x)
                if provided_ip.starts_with("10.") || provided_ip.starts_with("192.168.") {
                    local_ips.insert(server.clone(), provided_ip.clone());
                } else {
                    // It's a Tailscale IP (100.x) - we need a local IP
                    println!("{}", format!("  ⚠ {} has Tailscale IP {} but no local IP set", server, provided_ip).yellow());
                    println!("{}", format!("  Set {}_LOCAL_IP environment variable for local network DNS", server.to_uppercase()).yellow());
                }
            }
        }
        
        if local_ips.is_empty() {
            anyhow::bail!(
                "No local IPs found for AdGuard DNS setup.\n\
                For local network DNS, set environment variables like:\n\
                - MAPLE_LOCAL_IP=10.10.10.130\n\
                - WILLOW_LOCAL_IP=10.10.10.131\n\
                \n\
                These should be the LOCAL network IPs (10.x or 192.168.x), not Tailscale IPs (100.x)."
            );
        }
        use reqwest::Client;
        
        let client = Client::builder()
            .timeout(std::time::Duration::from_secs(10))
            .danger_accept_invalid_certs(true) // Allow self-signed certs
            .build()?;
        
        // AdGuard Home API base URL
        let base_url = if adguard_host.ends_with('/') {
            adguard_host.trim_end_matches('/')
        } else {
            adguard_host
        };
        
        // Authenticate and get session token
        let auth_url = format!("{}/control/login", base_url);
        let auth_body = serde_json::json!({
            "name": username,
            "password": password
        });
        
        println!("{}", format!("  Connecting to AdGuard Home at {}...", base_url).yellow());
        
        let auth_response = client
            .post(&auth_url)
            .json(&auth_body)
            .send()
            .await
            .map_err(|e| {
                anyhow::anyhow!(
                    "Failed to connect to AdGuard Home API at {}: {}\n  Check that:\n  - ADGUARD_HOST is correct (current: {})\n  - AdGuard Home is running and accessible\n  - Port is correct (usually 80 or 3000)\n  - Firewall allows connections",
                    base_url, e, adguard_host
                )
            })?;
        
        if !auth_response.status().is_success() {
            anyhow::bail!("AdGuard Home authentication failed: {}", auth_response.status());
        }
        
        // Extract session cookie from response
        let cookies: Vec<_> = auth_response
            .headers()
            .get_all("set-cookie")
            .iter()
            .filter_map(|h| h.to_str().ok())
            .collect();
        
        let session_cookie = cookies
            .iter()
            .find(|c| c.contains("agh_session"))
            .and_then(|c| c.split(';').next())
            .ok_or_else(|| anyhow::anyhow!("No session cookie received from AdGuard Home"))?;
        
        println!("{}", "  ✓ Authenticated with AdGuard Home".green());
        
        // Get existing DNS rewrites
        let list_url = format!("{}/control/rewrite/list", base_url);
        let list_response = client
            .get(&list_url)
            .header("Cookie", session_cookie)
            .send()
            .await?;
        
        let existing_rewrites: serde_json::Value = if list_response.status().is_success() {
            list_response.json().await.unwrap_or_else(|_| serde_json::json!([]))
        } else {
            serde_json::json!([])
        };
        
        // Build DNS rewrites to add
        let mut records_added = 0;
        let mut records_to_add = Vec::new();
        
        // Add server records using LOCAL IPs
        for server in &config.servers {
            if let Some(ip) = local_ips.get(server) {
                let fqdn = config.get_fqdn(server);
                records_to_add.push((fqdn.clone(), ip.clone(), format!("{} server (local)", server)));
            }
        }
        
        // Extract AdGuard Home IP from adguard_host (e.g., "http://10.10.10.1:80" -> "10.10.10.1")
        let adguard_ip = adguard_host
            .trim_start_matches("http://")
            .trim_start_matches("https://")
            .split(':')
            .next()
            .and_then(|host| {
                // Check if it's already an IP address
                if host.parse::<std::net::IpAddr>().is_ok() {
                    Some(host.to_string())
                } else {
                    // Try to resolve hostname (but for AdGuard, it's usually an IP)
                    None
                }
            });
        
        // Add service records (portainer, traefik, adguard, loki)
        // For traefik, use the dedicated Traefik IP if available in server_ips, otherwise use traefik_server IP
        let traefik_ip = server_ips.get("traefik")
            .or_else(|| {
                config.traefik_server.as_ref()
                    .and_then(|s| local_ips.get(s))
            })
            .or_else(|| local_ips.values().next());
        
        let service_ip = if let Some(traefik_server) = &config.traefik_server {
            local_ips.get(traefik_server)
                .or_else(|| local_ips.values().next())
        } else {
            local_ips.values().next()
        };
        
        if let Some(ip) = traefik_ip {
            records_to_add.push((
                format!("traefik.{}", config.base_domain),
                ip.clone(),
                "Traefik dashboard (local)".to_string(),
            ));
        }
        
        if let Some(ip) = service_ip {
            records_to_add.push((
                format!("portainer.{}", config.base_domain),
                ip.clone(),
                "Portainer (local)".to_string(),
            ));
            records_to_add.push((
                format!("loki.{}", config.base_domain),
                ip.clone(),
                "Loki (local)".to_string(),
            ));
        }
        
        // AdGuard Home should point to the AdGuard Home server IP (router), not the server IP
        if let Some(ip) = adguard_ip {
            records_to_add.push((
                format!("adguard.{}", config.base_domain),
                ip.clone(),
                "AdGuard Home (local)".to_string(),
            ));
        } else {
            println!("{}", format!("  ⚠ Could not extract IP from ADGUARD_HOST ({}), skipping adguard.{}. DNS record", adguard_host, config.base_domain).yellow());
        }
        
        // Check which records already exist and their current IPs
        let mut existing_rewrites_map: std::collections::HashMap<String, String> = std::collections::HashMap::new();
        if let Some(rewrites) = existing_rewrites.as_array() {
            for rewrite in rewrites {
                if let (Some(domain), Some(answer)) = (
                    rewrite.get("domain").and_then(|d| d.as_str()),
                    rewrite.get("answer").and_then(|a| a.as_str())
                ) {
                    existing_rewrites_map.insert(domain.to_string(), answer.to_string());
                }
            }
        }
        
        // Add new DNS rewrites or update existing ones with wrong IPs
        for (domain, ip, description) in records_to_add {
            // Check if rewrite already exists
            if let Some(existing_ip) = existing_rewrites_map.get(&domain) {
                if existing_ip == &ip {
                    // Already correct, skip
                    println!("{}", format!("  ✓ DNS rewrite already correct: {} → {}", domain, ip).green());
                    continue;
                } else {
                    // IP is wrong, need to update it
                    println!("{}", format!("  ⚠ DNS rewrite has wrong IP: {} → {} (should be {})", domain, existing_ip, ip).yellow());
                    println!("{}", format!("  Updating DNS rewrite: {} → {}", domain, ip).yellow());
                    
                    // Delete the old rewrite
                    let delete_url = format!("{}/control/rewrite/delete", base_url);
                    let delete_body = serde_json::json!({
                        "domain": domain
                    });
                    
                    let delete_response = client
                        .post(&delete_url)
                        .header("Cookie", session_cookie)
                        .json(&delete_body)
                        .send()
                        .await?;
                    
                    if !delete_response.status().is_success() {
                        let error_text = delete_response.text().await.unwrap_or_default();
                        println!("{}", format!("  ⚠ Failed to delete old DNS rewrite {}: {}", domain, error_text).yellow());
                        continue;
                    }
                }
            }
            
            let rewrite_url = format!("{}/control/rewrite/add", base_url);
            let rewrite_body = serde_json::json!({
                "domain": domain,
                "answer": ip,
                "enabled": true
            });
            
            let rewrite_response = client
                .post(&rewrite_url)
                .header("Cookie", session_cookie)
                .json(&rewrite_body)
                .send()
                .await?;
            
            if rewrite_response.status().is_success() {
                println!("{}", format!("  ✓ Added DNS rewrite: {} → {} ({})", domain, ip, description).green());
                records_added += 1;
            } else {
                let error_text = rewrite_response.text().await.unwrap_or_default();
                println!("{}", format!("  ⚠ Failed to add DNS rewrite {} → {}: {}", domain, ip, error_text).yellow());
            }
        }
        
        if records_added > 0 {
            println!("{}", format!("  ✓ Successfully added {} DNS rewrite(s) to AdGuard Home", records_added).green());
        } else {
            println!("{}", "  ℹ No new DNS rewrites needed (all already exist)".cyan());
        }
        
        // Remove home.arpa DNS rewrites if they exist
        println!("{}", "  Removing home.arpa DNS rewrites...".yellow());
        let removed_count = Self::remove_home_arpa_rewrites_impl(&client, &base_url, &session_cookie).await?;
        if removed_count > 0 {
            println!("{}", format!("  ✓ Removed {} home.arpa DNS rewrite(s)", removed_count).green());
        } else {
            println!("{}", "  ℹ No home.arpa DNS rewrites found to remove".cyan());
        }
        
        Ok(())
    }

    /// Remove home.arpa DNS rewrites from AdGuard Home
    async fn remove_home_arpa_rewrites_impl(
        client: &reqwest::Client,
        base_url: &str,
        session_cookie: &str,
    ) -> Result<usize> {
        // Get existing DNS rewrites
        let list_url = format!("{}/control/rewrite/list", base_url);
        let list_response = client
            .get(&list_url)
            .header("Cookie", session_cookie)
            .send()
            .await?;
        
        let existing_rewrites: serde_json::Value = if list_response.status().is_success() {
            list_response.json().await.unwrap_or_else(|_| serde_json::json!([]))
        } else {
            serde_json::json!([])
        };
        
        let mut removed_count = 0;
        
        // Find and remove home.arpa rewrites
        if let Some(rewrites) = existing_rewrites.as_array() {
            for rewrite in rewrites {
                if let Some(domain) = rewrite.get("domain").and_then(|d| d.as_str()) {
                    if domain.ends_with(".home.arpa") {
                        let delete_url = format!("{}/control/rewrite/delete", base_url);
                        let delete_body = serde_json::json!({
                            "domain": domain
                        });
                        
                        let delete_response = client
                            .post(&delete_url)
                            .header("Cookie", session_cookie)
                            .json(&delete_body)
                            .send()
                            .await?;
                        
                        if delete_response.status().is_success() {
                            if let Some(answer) = rewrite.get("answer").and_then(|a| a.as_str()) {
                                println!("{}", format!("    ✓ Removed: {} → {}", domain, answer).green());
                            } else {
                                println!("{}", format!("    ✓ Removed: {}", domain).green());
                            }
                            removed_count += 1;
                        } else {
                            let error_text = delete_response.text().await.unwrap_or_default();
                            println!("{}", format!("    ⚠ Failed to remove {}: {}", domain, error_text).yellow());
                        }
                    }
                }
            }
        }
        
        Ok(removed_count)
    }

}
