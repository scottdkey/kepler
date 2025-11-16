use crate::config::find_project_root_fallback;
use crate::config::types::*;
use anyhow::{Context, Result};
use colored::*;
use std::env;

/// Load environment variables from .env file, 1Password, or system
pub fn load_env_vars() -> Result<()> {
    let project_root = find_project_root_fallback()?;

    // Try to load from .env file first
    let env_file = project_root.join(".env");
    if env_file.exists() {
        dotenv::from_path(&env_file).ok();
    }

    // Try to load from 1Password if available (local development)
    // Note: Environment variables from direnv/.envrc should already be loaded
    // This is a fallback if direnv isn't being used
    if env::var("CI").is_err() && env::var("GITHUB_ACTIONS").is_err() {
        // Only try 1Password in local environment
        load_from_1password().ok(); // Don't fail if 1Password isn't available
    }

    Ok(())
}

/// Load environment variables from 1Password using op CLI
fn load_from_1password() -> Result<()> {
    use std::process::Command;

    // Check if op CLI is available
    if Command::new("op").arg("--version").output().is_err() {
        eprintln!(
            "{}",
            "1Password CLI (op) not found. Skipping 1Password secret loading.".yellow()
        );
        return Ok(()); // 1Password CLI not available, skip
    }

    // Check if user is signed in
    let signin_check = Command::new("op").arg("whoami").output();

    if signin_check.is_err() || !signin_check.as_ref().unwrap().status.success() {
        // Try to auto-sign in if OP_ACCOUNT is set
        if let Ok(op_account) = env::var("OP_ACCOUNT") {
            eprintln!(
                "{}",
                format!("🔐 Signing in to 1Password account: {}", op_account).cyan()
            );
            let signin_result = Command::new("op")
                .arg("signin")
                .arg("--account")
                .arg(&op_account)
                .output();

            if signin_result.is_ok() && signin_result.as_ref().unwrap().status.success() {
                eprintln!("{}", "✓ Signed in to 1Password".green());
            } else {
                eprintln!(
                    "{}",
                    "1Password CLI not signed in. Run 'op signin' first.".yellow()
                );
                return Ok(()); // Not signed in, skip
            }
        } else {
            // Try to auto-detect and sign in to single account
            let accounts_output = Command::new("op")
                .arg("account")
                .arg("list")
                .arg("--format")
                .arg("json")
                .output();

            if let Ok(accounts_result) = accounts_output {
                if accounts_result.status.success() {
                    if let Ok(accounts_json) =
                        serde_json::from_slice::<Vec<serde_json::Value>>(&accounts_result.stdout)
                    {
                        if accounts_json.len() == 1 {
                            if let Some(account_url) =
                                accounts_json[0].get("url").and_then(|v| v.as_str())
                            {
                                eprintln!(
                                    "{}",
                                    format!("🔐 Signing in to 1Password account: {}", account_url)
                                        .cyan()
                                );
                                let signin_result = Command::new("op")
                                    .arg("signin")
                                    .arg("--account")
                                    .arg(account_url)
                                    .output();

                                if signin_result.is_ok()
                                    && signin_result.as_ref().unwrap().status.success()
                                {
                                    eprintln!("{}", "✓ Signed in to 1Password".green());
                                } else {
                                    eprintln!(
                                        "{}",
                                        "1Password CLI not signed in. Run 'op signin' first."
                                            .yellow()
                                    );
                                    return Ok(()); // Not signed in, skip
                                }
                            } else {
                                eprintln!(
                                    "{}",
                                    "1Password CLI not signed in. Run 'op signin' first.".yellow()
                                );
                                return Ok(()); // Not signed in, skip
                            }
                        } else {
                            eprintln!(
                                "{}",
                                "1Password CLI not signed in. Run 'op signin' first.".yellow()
                            );
                            return Ok(()); // Not signed in, skip
                        }
                    } else {
                        eprintln!(
                            "{}",
                            "1Password CLI not signed in. Run 'op signin' first.".yellow()
                        );
                        return Ok(()); // Not signed in, skip
                    }
                } else {
                    eprintln!(
                        "{}",
                        "1Password CLI not signed in. Run 'op signin' first.".yellow()
                    );
                    return Ok(()); // Not signed in, skip
                }
            } else {
                eprintln!(
                    "{}",
                    "1Password CLI not signed in. Run 'op signin' first.".yellow()
                );
                return Ok(()); // Not signed in, skip
            }
        }
    }

    // Try to get 1Password vault/item reference from env or use default
    // Default to homelab-env (same as shell script)
    let op_item = env::var("OP_ITEM").unwrap_or_else(|_| {
        // Try to check if automatons/homelab-env exists first (preferred)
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
            // Fallback to homelab-env (same as shell script)
            "homelab-env".to_string()
        }
    });

    eprintln!(
        "{}",
        format!("Loading secrets from 1Password item: {}", op_item).cyan()
    );

    // Get environment variables from 1Password
    let output = Command::new("op")
        .arg("item")
        .arg("get")
        .arg(&op_item)
        .arg("--format")
        .arg("json")
        .output()?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        eprintln!(
            "{}",
            format!("⚠ Could not load 1Password item '{}': {}", op_item, stderr).yellow()
        );
        eprintln!(
            "{}",
            format!("  Make sure the item exists and you have access to it.").yellow()
        );
        eprintln!(
            "{}",
            format!("  You can specify a different item with: export OP_ITEM=<vault>/<item>")
                .yellow()
        );
        return Ok(()); // Item not found or not accessible, skip
    }

    // Parse 1Password item JSON
    let item_json: serde_json::Value =
        serde_json::from_slice(&output.stdout).context("Failed to parse 1Password item JSON")?;

    let mut loaded_count = 0;

    // Extract fields from top-level fields array
    if let Some(fields) = item_json.get("fields").and_then(|f| f.as_array()) {
        for field in fields {
            if let (Some(label), Some(value_obj)) = (
                field.get("label").and_then(|l| l.as_str()),
                field.get("value"),
            ) {
                let value = if let Some(value_str) = value_obj.as_str() {
                    value_str.to_string()
                } else if let Some(value_obj) = value_obj.as_object() {
                    value_obj
                        .get("value")
                        .and_then(|v| v.as_str())
                        .map(|s| s.to_string())
                        .unwrap_or_default()
                } else {
                    continue;
                };

                if value.is_empty() {
                    continue;
                }

                if env::var(label).is_err() {
                    unsafe {
                        env::set_var(label, &value);
                    }
                    loaded_count += 1;
                    eprintln!("{}", format!("  ✓ Loaded: {}", label).green());
                } else {
                    eprintln!(
                        "{}",
                        format!("  ⊘ Skipped: {} (already set in environment)", label).yellow()
                    );
                }
            }
        }
    }

    // Also check sections (1Password items can have sections with fields)
    if let Some(sections) = item_json.get("sections").and_then(|s| s.as_array()) {
        for section in sections {
            if let Some(section_fields) = section.get("fields").and_then(|f| f.as_array()) {
                for field in section_fields {
                    if let (Some(label), Some(value_obj)) = (
                        field.get("label").and_then(|l| l.as_str()),
                        field.get("value"),
                    ) {
                        let value = if let Some(value_str) = value_obj.as_str() {
                            value_str.to_string()
                        } else if let Some(value_obj) = value_obj.as_object() {
                            value_obj
                                .get("value")
                                .and_then(|v| v.as_str())
                                .map(|s| s.to_string())
                                .unwrap_or_default()
                        } else {
                            continue;
                        };

                        if value.is_empty() {
                            continue;
                        }

                        if env::var(label).is_err() {
                            unsafe {
                                env::set_var(label, &value);
                            }
                            loaded_count += 1;
                            eprintln!("{}", format!("  ✓ Loaded: {}", label).green());
                        } else {
                            eprintln!(
                                "{}",
                                format!("  ⊘ Skipped: {} (already set in environment)", label)
                                    .yellow()
                            );
                        }
                    }
                }
            }
        }
    }

    if loaded_count > 0 {
        eprintln!(
            "{}",
            format!(
                "✓ Loaded {} environment variables from 1Password",
                loaded_count
            )
            .green()
        );
    } else {
        eprintln!(
            "{}",
            "⚠ No environment variables loaded from 1Password item".yellow()
        );
    }

    Ok(())
}

/// Load configuration from environment variables
pub fn load_from_env() -> Result<Config> {
    use std::collections::HashMap;
    use std::process::Command;

    let base_domain = env::var("BASE_DOMAIN").unwrap_or_else(|_| "scottkey.me".to_string());

    let servers_str = env::var("SERVERS")
        .context(
            "SERVERS environment variable is not set.\n\
            To fix this:\n\
            - Local: Add SERVERS=server1,server2,server3 to your .env file\n\
            - CI/CD: Add SERVERS as a repository variable in GitHub (Settings → Secrets and variables → Actions → Variables)\n\
            Example: SERVERS=willow,maple"
        )?;

    let servers: Vec<String> = servers_str
        .split(',')
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect();

    if servers.is_empty() {
        anyhow::bail!("SERVERS list is empty");
    }

    let ssh_user = env::var("SSH_USER").unwrap_or_else(|_| "root".to_string());

    let traefik_server = env::var("TRAEFIK_SERVER").ok();
    if let Some(ref traefik) = traefik_server {
        if !servers.contains(traefik) {
            eprintln!(
                "{}",
                format!(
                    "Warning: TRAEFIK_SERVER ({}) is not in SERVERS list",
                    traefik
                )
                .yellow()
            );
        }
    } else {
        eprintln!(
            "{}",
            "Warning: TRAEFIK_SERVER is not set. Traefik deployment will fail.".yellow()
        );
        eprintln!("{}", "  To fix this:".yellow());
        eprintln!("    - Local: Add TRAEFIK_SERVER=<server-name> to your .env file");
        eprintln!("    - CI/CD: Add TRAEFIK_SERVER as a repository variable in GitHub");
        eprintln!("    - TRAEFIK_SERVER must be one of the servers in your SERVERS list");
    }

    let traefik_acme_email =
        env::var("TRAEFIK_ACME_EMAIL").unwrap_or_else(|_| format!("admin@{}", base_domain));

    let ssh_key_path = env::var("SSH_KEY_PATH").ok().map(|s| {
        shellexpand::full(&s)
            .map(|s| s.to_string())
            .unwrap_or_else(|_| s)
    });

    let tailnet_name = env::var("TAILNET_NAME")
        .or_else(|_| env::var("TAILSCALE_TAILNET"))
        .ok();

    // Get Portainer host
    let portainer_host = if let Ok(host) = env::var("PORTAINER_HOST") {
        Some(host)
    } else if let Some(ref tailnet) = tailnet_name {
        let local_hostname = env::var("HOSTNAME").unwrap_or_else(|_| {
            Command::new("hostname")
                .arg("-s")
                .output()
                .ok()
                .and_then(|o| String::from_utf8(o.stdout).ok())
                .unwrap_or_else(|| "localhost".to_string())
        });
        Some(format!("{}.{}:9000", local_hostname.trim(), tailnet))
    } else {
        None
    };

    let deploy_env = if env::var("CI").is_ok() || env::var("GITHUB_ACTIONS").is_ok() {
        DeployEnv::Ci
    } else {
        DeployEnv::Local
    };

    let project_root = find_project_root_fallback()?;

    // Build server configs from environment variables
    let mut server_configs = HashMap::new();
    for server in &servers {
        // Get IPs (with inference fallback)
        let local_ip = env::var(&format!("{}_LOCAL_IP", server.to_uppercase())).ok();
        let tailscale_ip = env::var(&format!("{}_TAILSCALE_IP", server.to_uppercase())).ok();

        // Get server-specific SSH config
        let server_ssh_user = env::var(&format!("{}_SSH_USER", server.to_uppercase()))
            .ok()
            .or_else(|| Some(ssh_user.clone()));
        let server_ssh_key = env::var(&format!("{}_SSH_KEY_PATH", server.to_uppercase()))
            .ok()
            .or_else(|| ssh_key_path.clone());

        // Check if Unraid server
        // Consider it Unraid if UNRAID_URL, UNRAID_TOKEN, or UNRAID_AUTH_TOKEN is set
        let server_type = if env::var(&format!("{}_UNRAID_URL", server.to_uppercase())).is_ok()
            || env::var(&format!("{}_UNRAID_TOKEN", server.to_uppercase())).is_ok()
            || env::var(&format!("{}_UNRAID_AUTH_TOKEN", server.to_uppercase())).is_ok()
        {
            ServerType::Unraid
        } else {
            ServerType::Regular
        };

        // Get Unraid config if applicable
        let unraid_config = if matches!(server_type, ServerType::Unraid) {
            let unraid_url = env::var(&format!("{}_UNRAID_URL", server.to_uppercase()))
                .unwrap_or_else(|_| {
                    // Try to construct from local IP or FQDN
                    if let Some(ref ip) = local_ip {
                        format!("http://{}", ip)
                    } else {
                        format!("http://{}.{}", server, base_domain)
                    }
                });
            // Support both UNRAID_TOKEN and UNRAID_AUTH_TOKEN for backwards compatibility
            let graphql_token = env::var(&format!("{}_UNRAID_AUTH_TOKEN", server.to_uppercase()))
                .ok()
                .or_else(|| env::var(&format!("{}_UNRAID_TOKEN", server.to_uppercase())).ok());
            Some(UnraidConfig {
                url: unraid_url,
                graphql_auth_token: graphql_token,
            })
        } else {
            None
        };

        // Get Docker config
        let docker_port = env::var(&format!("{}_DOCKER_PORT", server.to_uppercase()))
            .ok()
            .and_then(|p| p.parse().ok())
            .unwrap_or(2375);
        let docker_use_tls = env::var(&format!("{}_DOCKER_USE_TLS", server.to_uppercase()))
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(false);

        let server_config = ServerConfig {
            name: server.clone(),
            server_type,
            local_ip,
            tailscale_ip,
            ssh: SshConfig {
                user: server_ssh_user,
                key_path: server_ssh_key,
            },
            unraid: unraid_config,
            docker: DockerConfig {
                api_port: docker_port,
                use_tls: docker_use_tls,
            },
        };
        server_configs.insert(server.clone(), server_config);
    }

    // Load AdGuard config from env
    let adguard_network = env::var("ADGUARD_NETWORK")
        .ok()
        .and_then(|n| match n.to_lowercase().as_str() {
            "local" => Some(AdGuardNetwork::Local),
            "tailnet" => Some(AdGuardNetwork::Tailnet),
            "auto" => Some(AdGuardNetwork::Auto),
            _ => None,
        })
        .unwrap_or(AdGuardNetwork::Auto);

    let adguard_auto_detect = env::var("ADGUARD_AUTO_DETECT")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(true);

    let adguard_config = AdGuardConfig {
        host: env::var("ADGUARD_HOST").ok(),
        username: env::var("ADGUARD_USERNAME").ok(),
        password: env::var("ADGUARD_PASSWORD").ok(),
        network: adguard_network,
        auto_detect: adguard_auto_detect,
    };

    Ok(Config {
        base_domain,
        servers,
        ssh_user,
        traefik_server,
        traefik_acme_email,
        ssh_key_path,
        tailnet_name,
        portainer_host,
        deploy_env,
        project_root,
        server_configs,
        adguard_config,
    })
}
