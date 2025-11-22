// AdGuard Home auto-detection
use anyhow::Result;
use colored::*;
use std::io::{self, Write};
use std::process::Command;

/// Auto-detect AdGuard Home instance
pub async fn auto_detect_adguard_home() -> Result<Option<(String, String, String)>> {
    use reqwest::Client;
    use tokio::time::{timeout, Duration};

    println!("{}", "  Discovering AdGuard Home...".yellow());

    // 1. Get DNS server IP (often AdGuard Home)
    let mut candidate_urls = Vec::new();

    // Check system DNS settings
    if cfg!(target_os = "macos") {
        let output = Command::new("scutil").arg("--dns").output();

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
                        candidate_urls.push(format!("http://{}:80", ip)); // Port 80 first
                        candidate_urls.push(format!("http://{}:3000", ip));
                        candidate_urls.push(format!("http://{}:8080", ip));
                    }
                }
            }
        }
    }

    // 3. Add common router IPs (check port 80 first, then 3000)
    let common_ips = vec![
        "192.168.1.1",
        "192.168.0.1",
        "10.0.0.1",
        "10.10.10.1",
        "172.16.0.1",
    ];
    for ip in common_ips {
        candidate_urls.push(format!("http://{}:80", ip)); // Port 80 first (most common)
        candidate_urls.push(format!("http://{}:3000", ip));
    }

    // Remove duplicates
    candidate_urls.sort();
    candidate_urls.dedup();

    if candidate_urls.is_empty() {
        return Ok(None);
    }

    println!(
        "{}",
        format!(
            "  Found {} potential AdGuard Home URLs to test...",
            candidate_urls.len()
        )
        .yellow()
    );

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
                    Ok(Ok(response))
                        if response.status().is_success() || response.status().as_u16() == 405 =>
                    {
                        println!("{}", format!("  ✓ Found AdGuard Home at: {}", url).green());
                        working_urls.push(url.clone());
                    }
                    _ => {}
                }
            }
        }
    }

    if working_urls.is_empty() {
        println!(
            "{}",
            "  No AdGuard Home instances found automatically.".yellow()
        );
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
    println!(
        "{}",
        format!("AdGuard Home detected at: {}", selected_url).cyan()
    );
    println!(
        "{}",
        "Please provide your AdGuard Home credentials:".yellow()
    );

    print!("Username [admin]: ");
    io::stdout().flush()?;
    let mut username = String::new();
    io::stdin().read_line(&mut username)?;
    let username = username.trim();
    let username = if username.is_empty() {
        "admin"
    } else {
        username
    }
    .to_string();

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

    match timeout(
        Duration::from_secs(5),
        test_client.post(&auth_url).json(&auth_body).send(),
    )
    .await
    {
        Ok(Ok(response)) if response.status().is_success() => {
            println!("{}", "  ✓ Credentials verified".green());
            Ok(Some((selected_url, username, password)))
        }
        Ok(Ok(response)) => {
            println!(
                "{}",
                format!("  ⚠ Authentication failed: {}", response.status()).yellow()
            );
            Ok(None)
        }
        Err(e) => {
            println!("{}", format!("  ⚠ Connection error: {}", e).yellow());
            Ok(None)
        }
        _ => Ok(None),
    }
}
