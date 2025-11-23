// Cloudflare API token setup
use super::client::CloudflareClient;
use super::email::configure_email_forwarding;
use anyhow::{Context, Result};
use colored::*;
use std::io::{self, Write};
use std::process::Command;

/// Setup Cloudflare API token by opening browser and storing in 1Password
pub async fn setup_token() -> Result<()> {
    println!("{}", "🔐 Cloudflare API Token Setup".cyan());
    println!();

    // Check if 1Password CLI is available
    if Command::new("op").arg("--version").output().is_err() {
        anyhow::bail!(
            "1Password CLI (op) not found. Please install it first:\n  brew install --cask 1password-cli"
        );
    }

    // Check if signed in to 1Password
    let signin_check = Command::new("op").arg("whoami").output();
    if signin_check.is_err() || !signin_check.as_ref().unwrap().status.success() {
        println!(
            "{}",
            "⚠ 1Password CLI not signed in. Attempting to sign in...".yellow()
        );

        // Try to auto-sign in if OP_ACCOUNT is set
        if let Ok(op_account) = std::env::var("OP_ACCOUNT") {
            println!(
                "{}",
                format!("  Signing in to account: {}", op_account).cyan()
            );
            let signin_result = Command::new("op")
                .arg("signin")
                .arg("--account")
                .arg(&op_account)
                .output();

            if signin_result.is_err() || !signin_result.as_ref().unwrap().status.success() {
                anyhow::bail!("Failed to sign in to 1Password. Please run 'op signin' first.");
            }
            println!("{}", "  ✓ Signed in to 1Password".green());
        } else {
            anyhow::bail!(
                "1Password CLI not signed in. Please run 'op signin' first or set OP_ACCOUNT environment variable."
            );
        }
    }

    // Determine 1Password item name
    let op_item = std::env::var("OP_ITEM").unwrap_or_else(|_| {
        // Check if automatons/homelab-env exists
        if Command::new("op")
            .arg("item")
            .arg("get")
            .arg("automatons/homelab-env")
            .arg("--format")
            .arg("json")
            .output()
            .is_ok()
        {
            "automatons/homelab-env".to_string()
        } else {
            "homelab-env".to_string()
        }
    });

    println!("{}", format!("  Using 1Password item: {}", op_item).cyan());
    println!();

    // Open Cloudflare token creation page
    println!(
        "{}",
        "📋 Opening Cloudflare API Token creation page...".cyan()
    );
    #[allow(unused_variables)]
    let token_url = "https://dash.cloudflare.com/profile/api-tokens";

    #[cfg(target_os = "macos")]
    {
        Command::new("open")
            .arg(token_url)
            .output()
            .context("Failed to open browser")?;
    }

    #[cfg(target_os = "linux")]
    {
        // Try xdg-open first, then fallback to other methods
        let _ = Command::new("xdg-open").arg(token_url).output();
    }

    #[cfg(target_os = "windows")]
    {
        Command::new("cmd")
            .args(["/C", "start", token_url])
            .output()
            .context("Failed to open browser")?;
    }

    println!("{}", "  ✓ Browser opened".green());
    println!();

    // Instructions
    println!("{}", "📝 Instructions:".yellow());
    println!("  1. Click 'Create Token'");
    println!("  2. Use 'Edit zone DNS' template (or create custom token)");
    println!("  3. Set permissions: Zone → DNS → Edit");
    println!("  4. Include your domain zone(s)");
    println!("  5. Copy the generated token");
    println!();

    // Get token from user
    print!("{}", "🔑 Paste your Cloudflare API token: ".cyan());
    io::stdout().flush()?;

    let mut token = String::new();
    io::stdin().read_line(&mut token)?;
    let token = token.trim();

    if token.is_empty() {
        anyhow::bail!("Token cannot be empty");
    }

    // Validate token format (Cloudflare tokens are typically 40 characters)
    if token.len() < 30 {
        println!(
            "{}",
            "⚠ Warning: Token seems too short. Cloudflare tokens are typically 40 characters."
                .yellow()
        );
        print!("{}", "Continue anyway? (y/N): ".yellow());
        io::stdout().flush()?;
        let mut confirm = String::new();
        io::stdin().read_line(&mut confirm)?;
        if confirm.trim().to_lowercase() != "y" {
            return Ok(());
        }
    }

    println!();
    println!("{}", "💾 Storing token in 1Password...".cyan());

    // Check if item exists
    let item_exists = Command::new("op")
        .arg("item")
        .arg("get")
        .arg(&op_item)
        .arg("--format")
        .arg("json")
        .output()
        .is_ok();

    if item_exists {
        // Update existing item
        println!(
            "{}",
            format!("  Updating existing item: {}", op_item).cyan()
        );

        // Get current item to preserve other fields
        let current_item = Command::new("op")
            .arg("item")
            .arg("get")
            .arg(&op_item)
            .arg("--format")
            .arg("json")
            .output()
            .context("Failed to get current 1Password item")?;

        if !current_item.status.success() {
            anyhow::bail!("Failed to read existing 1Password item");
        }

        // Check if CF_DNS_API_TOKEN field already exists
        let item_json: serde_json::Value = serde_json::from_slice(&current_item.stdout)
            .context("Failed to parse 1Password item JSON")?;

        let field_exists = if let Some(fields) = item_json.get("fields").and_then(|f| f.as_array())
        {
            fields.iter().any(|f| {
                f.get("label")
                    .and_then(|l| l.as_str())
                    .map(|l| l == "CF_DNS_API_TOKEN")
                    .unwrap_or(false)
            })
        } else {
            false
        };

        if field_exists {
            // Update existing field using op item edit
            // Format: op item edit <item> <field-label>[<field-type>]=<value>
            let update_result = Command::new("op")
                .arg("item")
                .arg("edit")
                .arg(&op_item)
                .arg(&format!("CF_DNS_API_TOKEN[concealed]={}", token))
                .output();

            if update_result.is_err() || !update_result.as_ref().unwrap().status.success() {
                // Fallback: use op inject or manual update
                println!(
                    "{}",
                    "  ⚠ Could not update field automatically. Please update manually:".yellow()
                );
                println!(
                    "{}",
                    format!("    1. Open 1Password and edit item: {}", op_item).yellow()
                );
                println!(
                    "{}",
                    "    2. Add or update field: CF_DNS_API_TOKEN (Concealed)".yellow()
                );
                println!("{}", format!("    3. Set value to: {}", token).yellow());
                return Ok(());
            }
        } else {
            // Add new field
            let add_result = Command::new("op")
                .arg("item")
                .arg("edit")
                .arg(&op_item)
                .arg(&format!("CF_DNS_API_TOKEN[concealed]={}", token))
                .output();

            if add_result.is_err() || !add_result.as_ref().unwrap().status.success() {
                println!(
                    "{}",
                    "  ⚠ Could not add field automatically. Please add manually:".yellow()
                );
                println!(
                    "{}",
                    format!("    1. Open 1Password and edit item: {}", op_item).yellow()
                );
                println!(
                    "{}",
                    "    2. Add field: CF_DNS_API_TOKEN (Concealed)".yellow()
                );
                println!("{}", format!("    3. Set value to: {}", token).yellow());
                return Ok(());
            }
        }
    } else {
        // Create new item
        println!("{}", format!("  Creating new item: {}", op_item).cyan());

        // Create item with the token
        // Note: op item create requires a template, so we'll guide user to create manually
        println!(
            "{}",
            "  ⚠ Item does not exist. Please create it manually:".yellow()
        );
        println!(
            "{}",
            format!(
                "    1. Open 1Password and create a new Secure Note: {}",
                op_item
            )
            .yellow()
        );
        println!(
            "{}",
            "    2. Add field: CF_DNS_API_TOKEN (Concealed)".yellow()
        );
        println!("{}", format!("    3. Set value to: {}", token).yellow());
        println!();
        println!("{}", "  Or run this command to create it:".cyan());
        println!(
            "{}",
            format!(
                "    op item create --category=SecureNote --title=\"{}\" --field=\"label=CF_DNS_API_TOKEN,type=concealed,value={}\"",
                op_item, token
            )
            .cyan()
        );
        return Ok(());
    }

    println!("{}", "  ✓ Token stored in 1Password".green());
    println!();

    // Ask if user wants to configure email forwarding
    println!("{}", "📧 Email Forwarding Setup".cyan());
    print!(
        "{}",
        "Would you like to configure email forwarding for your domain? (y/N): ".cyan()
    );
    io::stdout().flush()?;
    let mut configure_email = String::new();
    io::stdin().read_line(&mut configure_email)?;

    if configure_email.trim().to_lowercase() == "y" {
        // Get token from 1Password or environment (prefer the one we just stored)
        let api_token = CloudflareClient::from_env()
            .map(|c| c.api_token().to_string())
            .unwrap_or_else(|| token.to_string());

        // Load config to get domain and email
        let config = crate::config::Config::load().ok();
        let base_domain = config
            .as_ref()
            .map(|c| c.base_domain.clone())
            .unwrap_or_else(|| {
                print!("{}", "Enter your domain (e.g., example.com): ".cyan());
                io::stdout().flush().ok();
                let mut domain = String::new();
                io::stdin().read_line(&mut domain).ok();
                domain.trim().to_string()
            });

        // Try to get email from config (caddy.acme_email)
        let forwarding_email = config
            .as_ref()
            .map(|c| c.caddy_acme_email.clone())
            .filter(|e| !e.is_empty() && e.contains('@'))
            .unwrap_or_else(|| {
                print!(
                    "{}",
                    "Enter your real email address for forwarding: ".cyan()
                );
                io::stdout().flush().ok();
                let mut email = String::new();
                io::stdin().read_line(&mut email).ok();
                email.trim().to_string()
            });

        if !forwarding_email.is_empty() && !base_domain.is_empty() {
            println!();
            configure_email_forwarding(&base_domain, &forwarding_email, &api_token).await?;
        } else {
            println!(
                "{}",
                "  ⚠ Skipping email forwarding setup (missing domain or email)".yellow()
            );
        }
    }

    println!();
    println!("{}", "✅ Setup complete!".green());
    println!();
    println!(
        "{}",
        "The token will be automatically loaded when you:".cyan()
    );
    println!(
        "{}",
        "  - Run kepler commands (auto-loads from 1Password)".cyan()
    );
    println!("{}", "  - Use direnv (if configured)".cyan());
    println!();

    Ok(())
}
