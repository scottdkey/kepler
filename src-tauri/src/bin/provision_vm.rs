// Standalone binary to deploy a Debian VM
use anyhow::Result;
use clap::Parser;
use colored::*;
use kepler::config::Config;
use kepler::services::caddy::CaddyService;

#[derive(Parser)]
#[command(name = "deploy-vm")]
#[command(about = "Deploy a Debian VM with Docker, Docker Compose, and Portainer server")]
struct Args {
    /// Host IP or hostname
    host: String,
    /// SSH username
    #[arg(short, long, default_value = "skey")]
    user: String,
    /// SSH password (optional, will try to load from 1Password if not provided)
    #[arg(short, long)]
    password: Option<String>,
}

#[tokio::main]
async fn main() -> Result<()> {
    let args = Args::parse();

    println!("{}", "Deploying Debian VM...".yellow());
    println!("{}", format!("  Host: {}", args.host).cyan());
    println!("{}", format!("  User: {}", args.user).cyan());
    println!();

    // Get password from argument, 1Password, or prompt
    let password = args
        .password
        .or_else(|| {
            // Try to get from 1Password using host-specific SSH password field
            let field_name = format!("{}_SSH_PASSWORD", args.host.to_uppercase());
            kepler::config::get_1password_field(&field_name)
        })
        .or_else(|| {
            // Try generic SSH_PASSWORD field
            kepler::config::get_1password_field("SSH_PASSWORD")
        })
        .unwrap_or_else(|| {
            // Fallback: prompt for password
            use std::io::{self, Write};
            print!("{}", "Enter SSH password: ".cyan());
            io::stdout().flush().ok();
            let mut pwd = String::new();
            io::stdin().read_line(&mut pwd).ok();
            pwd.trim().to_string()
        });

    // Try to load config, but create a minimal one if it fails
    let config = Config::load().unwrap_or_else(|_| {
        // Get base_domain from env or use placeholder
        let base_domain =
            std::env::var("BASE_DOMAIN").unwrap_or_else(|_| "example.com".to_string());
        // Create minimal config using the config module's utility function
        kepler::config::create_minimal_config_from_env(Some(args.user.clone()), Some(base_domain))
    });

    CaddyService::deploy_vm(&config, &args.host, &args.user, &password).await?;

    println!();
    println!("{}", "✓ Deployment complete!".green());
    println!("{}", "  The VM now has:".cyan());
    println!("{}", "    - SSH key installed".cyan());
    println!("{}", "    - Docker installed".cyan());
    println!("{}", "    - Docker Compose installed".cyan());
    println!("{}", "    - Portainer server running".cyan());

    Ok(())
}
