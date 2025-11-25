use crate::config::Config;
use anyhow::Result;
use colored::*;
use std::process::{Command, Stdio};

pub async fn test_connectivity(config: &Config) -> Result<()> {
    println!("{}", "=== Connectivity Test ===".green());
    println!();

    for server in &config.servers {
        test_host(config, server).await?;
    }

    println!("{}", "=== Test Complete ===".green());
    Ok(())
}

async fn test_host(config: &Config, hostname: &str) -> Result<()> {
    let fqdn = config.get_fqdn(hostname);
    println!("{}", format!("Testing {} ({})...", hostname, fqdn).yellow());

    // DNS Resolution
    print!("  DNS Resolution: ");
    if let Some(ip) = resolve_dns(&fqdn).await? {
        println!("{}", format!("✓ {}", ip).green());
        if ip.starts_with("100.") {
            println!("    {}", "✓ Looks like a Tailscale IP".green());
        } else {
            println!(
                "    {}",
                "⚠ Not a Tailscale IP (expected 100.x.x.x)".yellow()
            );
        }
    } else {
        println!("{}", "✗ Cannot resolve".red());
        println!("    DNS is configured automatically via AdGuard Home during deployment");
        return Ok(());
    }

    // Ping test
    print!("  Ping: ");
    if ping_host(&fqdn).await? {
        println!("{}", "✓ Reachable".green());
    } else {
        println!(
            "{}",
            "⚠ Not reachable (may be firewall/ICMP disabled)".yellow()
        );
    }

    // SSH test
    print!("  SSH: ");
    let ssh_key = get_ssh_key_path(config)?;
    if test_ssh(config, &fqdn, &ssh_key).await? {
        println!("{}", "✓ Accessible".green());
    } else {
        println!("{}", "⚠ Not accessible".yellow());
        println!("    {}", "Troubleshooting:".yellow());
        println!(
            "      - Ensure SSH key exists: {}",
            ssh_key
                .as_ref()
                .map(|k| k.display().to_string())
                .unwrap_or_else(|| "not configured".to_string())
        );
        println!("      - Test manually: ssh {}@{}", config.ssh_user, fqdn);
        println!(
            "      - Copy your public key: ssh-copy-id {}@{}",
            config.ssh_user, fqdn
        );
        println!("      - Or add manually to ~/.ssh/authorized_keys on the server");
    }

    println!();
    Ok(())
}

async fn resolve_dns(hostname: &str) -> Result<Option<String>> {
    let output = Command::new("getent").arg("hosts").arg(hostname).output()?;

    if output.status.success() {
        let stdout = String::from_utf8_lossy(&output.stdout);
        if let Some(line) = stdout.lines().next() {
            if let Some(ip) = line.split_whitespace().next() {
                return Ok(Some(ip.to_string()));
            }
        }
    }
    Ok(None)
}

async fn ping_host(hostname: &str) -> Result<bool> {
    let output = Command::new("ping")
        .arg("-c")
        .arg("1")
        .arg("-W")
        .arg("2")
        .arg(hostname)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .output()?;

    Ok(output.status.success())
}

async fn test_ssh(
    config: &Config,
    fqdn: &str,
    ssh_key: &Option<std::path::PathBuf>,
) -> Result<bool> {
    let mut cmd = Command::new("ssh");
    cmd.arg("-o").arg("ConnectTimeout=5");
    cmd.arg("-o").arg("StrictHostKeyChecking=no");
    cmd.arg("-o").arg("BatchMode=yes");

    if let Some(ref key) = ssh_key {
        cmd.arg("-i").arg(key);
    }

    cmd.arg(format!("{}@{}", config.ssh_user, fqdn));
    cmd.arg("echo 'OK'");
    cmd.stdout(Stdio::null());
    cmd.stderr(Stdio::null());

    Ok(cmd.status()?.success())
}

fn get_ssh_key_path(config: &Config) -> Result<Option<std::path::PathBuf>> {
    match config.deploy_env {
        crate::config::DeployEnv::Ci => {
            let ssh_dir = std::path::PathBuf::from(std::env::var("HOME")?).join(".ssh");
            let key_path = ssh_dir.join("id_rsa");
            if !key_path.exists() {
                eprintln!("{}", "⚠ SSH key not found in CI environment".yellow());
                eprintln!("    Ensure SSH_PRIVATE_KEY secret is set in GitHub Actions");
            }
            Ok(Some(key_path))
        }
        crate::config::DeployEnv::Local => {
            if let Some(ref key_path) = config.ssh_key_path {
                let expanded = shellexpand::full(key_path.as_str())
                    .map(|s| s.to_string())
                    .unwrap_or_else(|_| key_path.to_string());
                let key_path_buf = std::path::PathBuf::from(expanded);
                if !key_path_buf.exists() {
                    eprintln!(
                        "{}",
                        format!("⚠ SSH key not found: {}", key_path_buf.display()).yellow()
                    );
                    eprintln!("    Set SSH_KEY_PATH in Cargo.toml [package.metadata.kepler.ssh] or as an environment variable, or use default: ~/.ssh/id_rsa");
                }
                Ok(Some(key_path_buf))
            } else {
                let default_key =
                    std::path::PathBuf::from(std::env::var("HOME")?).join(".ssh/id_rsa");
                if !default_key.exists() {
                    eprintln!(
                        "{}",
                        format!("⚠ Default SSH key not found: {}", default_key.display()).yellow()
                    );
                    eprintln!("    Generate one: ssh-keygen -t rsa -b 4096");
                    eprintln!("    Or set SSH_KEY_PATH in Cargo.toml [package.metadata.kepler.ssh] or as an environment variable");
                }
                Ok(Some(default_key))
            }
        }
    }
}
