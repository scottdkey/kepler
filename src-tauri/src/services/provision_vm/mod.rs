// VM provisioning service - provisions Debian VMs with Docker, Docker Compose, and Portainer
use crate::config::Config;
use crate::utils::logger::{info_msg, success_msg};
use anyhow::Result;
use colored::*;
use std::io::{self, Write};

mod deploy;

/// Provision a Debian VM with Docker, Docker Compose, and Portainer
pub async fn provision_vm(
    config: &Config,
    host: &str,
    username: &str,
    password: &str,
) -> Result<()> {
    info_msg(&format!("Provisioning Debian VM: {}", host));
    println!("{}", format!("  Host: {}", host).cyan());
    println!("{}", format!("  User: {}", username).cyan());
    println!();

    deploy::deploy_vm(config, host, username, password).await?;

    success_msg("VM provisioning complete!");

    Ok(())
}

/// Get password from various sources (argument, 1Password, or prompt)
pub fn get_password(password: Option<String>, host: &str) -> String {
    password
        .or_else(|| {
            // Try to get from 1Password using host-specific SSH password field
            let field_name = format!("{}_SSH_PASSWORD", host.to_uppercase());
            crate::config::get_1password_field(&field_name)
        })
        .or_else(|| {
            // Try generic SSH_PASSWORD field
            crate::config::get_1password_field("SSH_PASSWORD")
        })
        .unwrap_or_else(|| {
            // Fallback: prompt for password
            print!("{}", "Enter SSH password: ".cyan());
            io::stdout().flush().ok();
            let mut pwd = String::new();
            io::stdin().read_line(&mut pwd).ok();
            pwd.trim().to_string()
        })
}
