use crate::config::Config;
use anyhow::{Context, Result};
use colored::*;
use std::io::{self, Write};
use std::process::Command;

/// Setup GitHub token for Docker registry access
pub async fn setup_github_token() -> Result<()> {
    println!("{}", "🔐 GitHub Token Setup".cyan());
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

    // Open GitHub token creation page
    println!(
        "{}",
        "📋 Opening GitHub Personal Access Token creation page...".cyan()
    );
    #[allow(unused_variables)]
    let token_url = "https://github.com/settings/tokens/new";

    #[cfg(target_os = "macos")]
    {
        Command::new("open")
            .arg(token_url)
            .output()
            .context("Failed to open browser")?;
    }

    #[cfg(target_os = "linux")]
    {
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
    println!("  1. Set token name (e.g., 'Kepler Docker Registry')");
    println!("  2. Set expiration (recommended: 90 days or custom)");
    println!("  3. Select scope: 'write:packages' (to push Docker images)");
    println!("  4. Optionally select 'read:packages' (to pull private images)");
    println!("  5. Click 'Generate token'");
    println!("  6. Copy the generated token (you'll only see it once!)");
    println!();

    // Get token from user
    print!("{}", "🔑 Paste your GitHub Personal Access Token: ".cyan());
    io::stdout().flush()?;

    let mut token = String::new();
    io::stdin().read_line(&mut token)?;
    let token = token.trim();

    if token.is_empty() {
        anyhow::bail!("Token cannot be empty");
    }

    // Validate token format (GitHub tokens start with ghp_)
    if !token.starts_with("ghp_") && token.len() < 40 {
        println!(
            "{}",
            "⚠ Warning: Token format seems incorrect. GitHub tokens typically start with 'ghp_' and are 40+ characters."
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

        // Check if GITHUB_TOKEN field already exists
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

        let item_json: serde_json::Value = serde_json::from_slice(&current_item.stdout)
            .context("Failed to parse 1Password item JSON")?;

        let field_exists = if let Some(fields) = item_json.get("fields").and_then(|f| f.as_array())
        {
            fields.iter().any(|f| {
                f.get("label")
                    .and_then(|l| l.as_str())
                    .map(|l| l == "GITHUB_TOKEN")
                    .unwrap_or(false)
            })
        } else {
            false
        };

        if field_exists {
            // Update existing field
            let update_result = Command::new("op")
                .arg("item")
                .arg("edit")
                .arg(&op_item)
                .arg(&format!("GITHUB_TOKEN[concealed]={}", token))
                .output();

            if update_result.is_err() || !update_result.as_ref().unwrap().status.success() {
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
                    "    2. Update field: GITHUB_TOKEN (Concealed)".yellow()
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
                .arg(&format!("GITHUB_TOKEN[concealed]={}", token))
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
                println!("{}", "    2. Add field: GITHUB_TOKEN (Concealed)".yellow());
                println!("{}", format!("    3. Set value to: {}", token).yellow());
                return Ok(());
            }
        }
    } else {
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
        println!("{}", "    2. Add field: GITHUB_TOKEN (Concealed)".yellow());
        println!("{}", format!("    3. Set value to: {}", token).yellow());
        return Ok(());
    }

    println!("{}", "  ✓ Token stored in 1Password".green());
    println!();
    println!("{}", "✅ Setup complete!".green());
    println!();
    println!(
        "{}",
        "The token will be automatically loaded when you:".cyan()
    );
    println!(
        "{}",
        "  - Run 'kepler install kepler --docker' (auto-loads from 1Password)".cyan()
    );
    println!("{}", "  - Set GITHUB_TOKEN environment variable".cyan());
    println!();

    Ok(())
}

/// Setup Portainer API key by authenticating and storing in 1Password
pub async fn setup_api_key() -> Result<()> {
    println!("{}", "🔐 Portainer API Key Setup".cyan());
    println!();

    // Get Portainer URL (prompt if not set)
    let portainer_url = std::env::var("PORTAINER_URL")
        .or_else(|_| {
            // Try to construct from PORTAINER_SERVER if config is available
            if let Ok(config) = Config::load() {
                crate::services::portainer::utils::get_portainer_url(&config)
                    .map_err(|_| std::env::VarError::NotPresent)
            } else {
                Err(std::env::VarError::NotPresent)
            }
        })
        .unwrap_or_else(|_| {
            println!(
                "{}",
                "Enter Portainer URL (e.g., http://192.168.1.100:9000):".yellow()
            );
            print!("Portainer URL: ");
            io::stdout().flush().unwrap();
            let mut input = String::new();
            io::stdin().read_line(&mut input).unwrap();
            input.trim().to_string()
        });

    if portainer_url.is_empty() {
        anyhow::bail!("Portainer URL is required");
    }

    println!("{}", format!("  Portainer URL: {}", portainer_url).cyan());
    println!();

    // Prompt for username and password
    print!("Username [admin]: ");
    io::stdout().flush()?;
    let mut username = String::new();
    io::stdin().read_line(&mut username)?;
    let username = username.trim();
    let username = if username.is_empty() {
        "admin"
    } else {
        username
    };

    print!("Password: ");
    io::stdout().flush()?;
    let password = rpassword::read_password()?;

    println!();
    println!("{}", "  Authenticating with Portainer...".yellow());

    // Authenticate and get JWT token
    let mut client =
        crate::services::portainer::api::PortainerApiClient::new(&portainer_url, "").await?;
    let jwt_token = client.authenticate(username, &password).await?;

    println!("{}", "  ✓ Authentication successful".green());
    println!();

    // Check if 1Password CLI is available
    if Command::new("op").arg("--version").output().is_err() {
        println!(
            "{}",
            "⚠ 1Password CLI not found. API key will not be stored.".yellow()
        );
        println!();
        println!("{}", "Your Portainer API key (JWT token):".cyan());
        println!("{}", jwt_token);
        println!();
        println!(
            "{}",
            "Set it with: export PORTAINER_API_KEY='<token above>'".yellow()
        );
        return Ok(());
    }

    // Check if signed in to 1Password
    let signin_check = Command::new("op").arg("whoami").output();
    if signin_check.is_err() || !signin_check.as_ref().unwrap().status.success() {
        println!(
            "{}",
            "⚠ 1Password CLI not signed in. API key will not be stored.".yellow()
        );
        println!();
        println!("{}", "Your Portainer API key (JWT token):".cyan());
        println!("{}", jwt_token);
        println!();
        println!(
            "{}",
            "Set it with: export PORTAINER_API_KEY='<token above>'".yellow()
        );
        return Ok(());
    }

    // Determine 1Password item name
    let op_item = std::env::var("OP_ITEM").unwrap_or_else(|_| {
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

    println!(
        "{}",
        format!("  Storing API key in 1Password item: {}", op_item).cyan()
    );

    // Store in 1Password
    let op_cmd = Command::new("op")
        .arg("item")
        .arg("edit")
        .arg(&op_item)
        .arg("--field")
        .arg(&format!("label=PORTAINER_API_KEY,value={}", jwt_token))
        .output();

    match op_cmd {
        Ok(output) if output.status.success() => {
            println!("{}", "  ✓ API key stored in 1Password".green());
        }
        _ => {
            // Try creating a new field if edit fails
            println!(
                "{}",
                "  ⚠ Could not update existing item, trying to add field...".yellow()
            );
            let add_cmd = Command::new("op")
                .arg("item")
                .arg("edit")
                .arg(&op_item)
                .arg("--field")
                .arg(&format!("PORTAINER_API_KEY={}", jwt_token))
                .output();

            if add_cmd.is_ok() && add_cmd.as_ref().unwrap().status.success() {
                println!("{}", "  ✓ API key stored in 1Password".green());
            } else {
                println!("{}", "  ⚠ Could not store in 1Password. API key:".yellow());
                println!("{}", jwt_token);
                println!();
                println!(
                    "{}",
                    "Set it with: export PORTAINER_API_KEY='<token above>'".yellow()
                );
            }
        }
    }

    println!();
    println!("{}", "✓ Portainer API key setup complete".green());
    println!();
    println!(
        "{}",
        "Note: JWT tokens expire. For permanent access, use an Access Token from Portainer UI:"
            .cyan()
    );
    println!("{}", "  1. Log in to Portainer".cyan());
    println!(
        "{}",
        "  2. Click your username (top-right) > My account".cyan()
    );
    println!("{}", "  3. Scroll to 'Access tokens' section".cyan());
    println!(
        "{}",
        "  4. Click 'Add access token' and copy the token".cyan()
    );
    println!(
        "{}",
        "  5. Update PORTAINER_API_KEY in 1Password with the new token".cyan()
    );
    println!();
    Ok(())
}
