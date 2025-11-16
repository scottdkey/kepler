use anyhow::{Context, Result};
use colored::*;
use crate::config::Config;
use std::io::Write;
use std::process::{Command, Stdio};
use std::path::PathBuf;
#[cfg(unix)]
use libc;
use tokio::process::Command as TokioCommand;

/// Set up SSH key for deployment
pub fn setup_ssh(config: &Config) -> Result<Option<PathBuf>> {
    match config.deploy_env {
        crate::config::DeployEnv::Ci => {
            let ssh_dir = std::path::PathBuf::from(std::env::var("HOME")?).join(".ssh");
            std::fs::create_dir_all(&ssh_dir)?;

            let ssh_key_path = ssh_dir.join("id_rsa");
            let ssh_private_key = std::env::var("SSH_PRIVATE_KEY")
                .context(
                    "SSH_PRIVATE_KEY secret is not set in GitHub Actions.\n\
                    To fix this:\n\
                    1. Go to your GitHub repository\n\
                    2. Navigate to Settings → Secrets and variables → Actions\n\
                    3. Click 'New repository secret'\n\
                    4. Name: SSH_PRIVATE_KEY\n\
                    5. Value: Paste your SSH private key (the contents of ~/.ssh/id_rsa or your deployment key)\n\
                    6. Click 'Add secret'\n\
                    \n\
                    To generate a new SSH key:\n\
                    ssh-keygen -t rsa -b 4096 -C 'github-actions@yourdomain.com' -f ~/.ssh/github_actions\n\
                    Then copy the private key (~/.ssh/github_actions) to the GitHub secret."
                )?;
            std::fs::write(&ssh_key_path, ssh_private_key)?;

            // Set permissions
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                std::fs::set_permissions(&ssh_key_path, std::fs::Permissions::from_mode(0o600))?;
            }

            Ok(Some(ssh_key_path))
        }
        crate::config::DeployEnv::Local => {
            let ssh_key_path = if let Some(ref key_path) = config.ssh_key_path {
                let expanded = shellexpand::full(key_path)
                    .map(|s| s.to_string())
                    .unwrap_or_else(|_| key_path.clone());
                PathBuf::from(expanded)
            } else {
                PathBuf::from(std::env::var("HOME")?).join(".ssh/id_rsa")
            };

            if !ssh_key_path.exists() {
                println!("{}", "⚠ SSH key not found".yellow());
                println!("{}", format!("  Path: {}", ssh_key_path.display()).yellow());
                println!();
                println!("{}", "Would you like to generate a new SSH key?".yellow());
                print!("  Generate new SSH key? [y/N]: ");
                std::io::stdout().flush()?;
                let mut input = String::new();
                std::io::stdin().read_line(&mut input)?;
                
                if input.trim().to_lowercase() == "y" {
                    generate_ssh_key(&ssh_key_path)?;
                    println!("{}", format!("✓ SSH key generated: {}", ssh_key_path.display()).green());
                } else {
                    anyhow::bail!(
                        "SSH key not found: {}\n\
                        Generate one with: ssh-keygen -t rsa -b 4096 -C 'your-email@example.com'",
                        ssh_key_path.display()
                    );
                }
            }

            Ok(Some(ssh_key_path))
        }
    }
}

fn generate_ssh_key(key_path: &PathBuf) -> Result<()> {
    let ssh_dir = key_path.parent()
        .ok_or_else(|| anyhow::anyhow!("Invalid SSH key path"))?;
    
    std::fs::create_dir_all(ssh_dir)?;
    
    let mut cmd = Command::new("ssh-keygen");
    cmd.arg("-t").arg("rsa");
    cmd.arg("-b").arg("4096");
    cmd.arg("-f").arg(key_path);
    cmd.arg("-N").arg(""); // No passphrase
    cmd.arg("-C").arg("kepler-deployment-key");
    cmd.arg("-q"); // Quiet mode
    
    let status = cmd.status()?;
    if !status.success() {
        anyhow::bail!("Failed to generate SSH key");
    }

    // Set permissions
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(key_path, std::fs::Permissions::from_mode(0o600))?;
        let pub_key_path = key_path.with_extension("pub");
        if pub_key_path.exists() {
            std::fs::set_permissions(&pub_key_path, std::fs::Permissions::from_mode(0o644))?;
        }
    }

    Ok(())
}

pub async fn setup_ssh_for_server(
    config: &Config,
    target_host: &str,
    ssh_key: &Option<PathBuf>,
) -> Result<bool> {
    // Test SSH connection first
    if test_ssh_connection(config, target_host, ssh_key).await? {
        return Ok(true);
    }

    // SSH connection failed - provide diagnostics
    println!("{}", format!("⚠ SSH connection failed for {}", target_host).yellow());
    println!();
    println!("{}", "If you previously ran ssh-copy-id and saw 'keys already exist',".yellow());
    println!("{}", "the connection should work. Since it doesn't, this suggests:".yellow());
    println!();
    println!("{}", "Possible issues:".yellow());
    println!("{}", "  • Wrong SSH key file is being used (check -i flag)".yellow());
    println!("{}", "  • Key has wrong permissions on server (~/.ssh should be 700, authorized_keys should be 600)".yellow());
    println!("{}", "  • SSH server configuration issue (PubkeyAuthentication disabled?)".yellow());
    println!("{}", "  • Network/firewall blocking the connection".yellow());
    println!("{}", "  • Different key was copied than the one being tested".yellow());
    println!();
    println!("{}", "Troubleshooting:".yellow());
    if let Some(ref key) = ssh_key {
        println!("{}", format!("  1. Test connection: ssh -v -i {} {}@{}", key.display(), config.ssh_user, target_host).cyan());
        println!("{}", format!("  2. Verify key matches: ssh-copy-id -f -i {} {}@{}", key.display(), config.ssh_user, target_host).cyan());
    } else {
        println!("{}", format!("  1. Test connection: ssh -v {}@{}", config.ssh_user, target_host).cyan());
        println!("{}", format!("  2. Verify key matches: ssh-copy-id -f {}@{}", config.ssh_user, target_host).cyan());
    }
    println!("{}", "  3. Check server logs: tail -f /var/log/auth.log (on server)".cyan());
    println!("{}", "  4. Check permissions: ls -la ~/.ssh/authorized_keys (on server)".cyan());
    println!();
    
    // Check if we have a TTY before prompting
    #[cfg(unix)]
    let has_tty = unsafe { libc::isatty(libc::STDIN_FILENO) == 1 };
    #[cfg(not(unix))]
    let has_tty = false;
    
    if !has_tty {
        println!("{}", "⚠ No TTY detected. Cannot prompt for input interactively.".yellow());
        println!("{}", "  Please run the SSH setup command manually:".yellow());
        if let Some(ref key) = ssh_key {
            println!("{}", format!("    ssh-copy-id -f -i {} {}@{}", key.display(), config.ssh_user, target_host).cyan());
        } else {
            println!("{}", format!("    ssh-copy-id -f {}@{}", config.ssh_user, target_host).cyan());
        }
        return Ok(false);
    }
    
    println!("{}", "Would you like to try copying the key again (with -f flag to force)?".yellow());
    println!();
    
    // Flush before prompting to ensure all output is visible
    std::io::stdout().flush()?;
    print!("{}", "  Set up SSH access? [y/N/skip]: ");
    std::io::stdout().flush()?;
    
    let mut input = String::new();
    std::io::stdin().read_line(&mut input)?;
    let trimmed = input.trim().to_lowercase();
    
    if trimmed == "skip" {
        println!("{}", "Skipping automatic SSH setup. Please run manually:".yellow());
        println!("{}", "  (Use -f flag if key already exists but connection fails)".yellow());
        if let Some(ref key) = ssh_key {
            println!("{}", format!("  ssh-copy-id -f -i {} {}@{}", key.display(), config.ssh_user, target_host).cyan());
        } else {
            println!("{}", format!("  ssh-copy-id -f {}@{}", config.ssh_user, target_host).cyan());
        }
        return Ok(false);
    }
    
    if trimmed != "y" {
        return Ok(false);
    }

    // Check if public key exists (for informational purposes)
    let pub_key_path = if let Some(ref key) = ssh_key {
        key.with_extension("pub")
            } else {
        PathBuf::from(std::env::var("HOME")?).join(".ssh/id_rsa.pub")
    };

    if !pub_key_path.exists() {
        eprintln!("{}", format!("✗ Public key not found: {}", pub_key_path.display()).red());
        eprintln!("{}", "  Generate an SSH key first or ensure the public key exists.".yellow());
        eprintln!("{}", "  Run: ssh-keygen -t rsa -b 4096".cyan());
        return Ok(false);
    }

    // Run interactively - ensure we're connected to the terminal
    #[cfg(unix)]
    let has_tty = unsafe { libc::isatty(libc::STDIN_FILENO) == 1 };
    #[cfg(not(unix))]
    let has_tty = true;
    
    if !has_tty {
        eprintln!("{}", "⚠ No TTY detected. Cannot prompt for password interactively.".yellow());
        eprintln!("{}", "  Please run this command manually:".yellow());
        eprintln!("{}", format!("    ssh-copy-id {}@{}", config.ssh_user, target_host).cyan());
        if let Some(ref key) = ssh_key {
            eprintln!("{}", format!("    ssh-copy-id -i {} {}@{}", key.display(), config.ssh_user, target_host).cyan());
        }
        return Ok(false);
    }

    // Provide manual instructions and exit
    println!();
    println!("{}", "═══════════════════════════════════════════════════════════".yellow());
    println!("{}", "  Manual SSH Key Setup Required".yellow().bold());
    println!("{}", "═══════════════════════════════════════════════════════════".yellow());
    println!();
    println!("{}", "To set up SSH access, please run the following command in your terminal:".yellow());
    println!();
    if let Some(ref key) = ssh_key {
        println!("{}", format!("  ssh-copy-id -i {} {}@{}", key.display(), config.ssh_user, target_host).cyan().bold());
    } else {
        println!("{}", format!("  ssh-copy-id {}@{}", config.ssh_user, target_host).cyan().bold());
    }
    println!();
    println!("{}", "You will be prompted for the server password.".yellow());
    println!();
    println!("{}", "Note: If you see a warning that keys already exist, you can:".yellow());
    println!("{}", "  1. Use the -f flag to force overwrite:".yellow());
    if let Some(ref key) = ssh_key {
        println!("{}", format!("     ssh-copy-id -f -i {} {}@{}", key.display(), config.ssh_user, target_host).cyan());
    } else {
        println!("{}", format!("     ssh-copy-id -f {}@{}", config.ssh_user, target_host).cyan());
    }
    println!("{}", "  2. Or verify the connection works:".yellow());
    if let Some(ref key) = ssh_key {
        println!("{}", format!("     ssh -i {} {}@{} 'echo OK'", key.display(), config.ssh_user, target_host).cyan());
    } else {
        println!("{}", format!("     ssh {}@{} 'echo OK'", config.ssh_user, target_host).cyan());
    }
    println!();
    println!("{}", "After copying your SSH key, you can run the deployment command again:".yellow());
    println!("{}", format!("  kepler deploy <service>").cyan());
    println!();
    println!("{}", "═══════════════════════════════════════════════════════════".yellow());
    println!();
    
    // Try to actually run ssh-copy-id if we have a key
    if let Some(ref key) = ssh_key {
        let pub_key = key.with_extension("pub");
        if pub_key.exists() {
            println!("{}", "Attempting to copy SSH key automatically...".yellow());
            let mut copy_cmd = Command::new("ssh-copy-id");
            copy_cmd.arg("-f"); // Force overwrite if exists
            copy_cmd.arg("-i").arg(key);
            copy_cmd.arg(format!("{}@{}", config.ssh_user, target_host));
            
            // Run with stdin connected to terminal for password prompt
            copy_cmd.stdin(std::process::Stdio::inherit());
            copy_cmd.stdout(std::process::Stdio::inherit());
            copy_cmd.stderr(std::process::Stdio::inherit());
            
            let status = copy_cmd.status();
            match status {
                Ok(s) if s.success() => {
                    println!("{}", "✓ SSH key copied successfully!".green());
                    println!("{}", "Testing connection...".yellow());
                    // Test the connection
                    if test_ssh_connection(config, target_host, ssh_key).await? {
                        println!("{}", "✓ SSH connection works with key authentication!".green());
                        return Ok(true);
                    } else {
                        println!("{}", "⚠ Key copied but connection test failed. Please check manually.".yellow());
                    }
                }
                Ok(_) => {
                    println!("{}", "⚠ ssh-copy-id failed. Please run manually (see command above).".yellow());
                }
                Err(e) => {
                    println!("{}", format!("⚠ Could not run ssh-copy-id: {}. Please run manually.", e).yellow());
                }
            }
        }
    }
    
    // Exit gracefully
    return Ok(false);
}

pub async fn test_ssh_connection(config: &Config, fqdn: &str, ssh_key: &Option<PathBuf>) -> Result<bool> {
    // Use a shorter timeout to fail fast
    let timeout_duration = std::time::Duration::from_secs(6);
    
    let result = tokio::time::timeout(timeout_duration, async {
        let mut cmd = TokioCommand::new("ssh");
        cmd.arg("-o").arg("StrictHostKeyChecking=no");
        cmd.arg("-o").arg("ConnectTimeout=4"); // 4 seconds for connection
        cmd.arg("-o").arg("ServerAliveInterval=1"); // Send keepalive every 1 second
        cmd.arg("-o").arg("ServerAliveCountMax=3"); // Max 3 keepalives before timeout
        cmd.arg("-o").arg("BatchMode=yes"); // Non-interactive - fails if password required
        cmd.arg("-o").arg("PasswordAuthentication=no"); // Explicitly disable password auth
        
        if let Some(ref key) = ssh_key {
            cmd.arg("-i").arg(key);
        }
        
        cmd.arg(format!("{}@{}", config.ssh_user, fqdn));
        cmd.arg("echo 'SSH OK'");
        cmd.stdout(Stdio::null());
        cmd.stderr(Stdio::piped());
        
        let mut child = cmd.spawn()
            .context("Failed to spawn SSH command")?;
        
        let status = child.wait().await
            .context("Failed to wait for SSH process")?;
        
        // Get stderr for diagnostics
        let stderr = if let Some(mut stderr) = child.stderr.take() {
            use tokio::io::AsyncReadExt;
            let mut stderr_str = String::new();
            let _ = stderr.read_to_string(&mut stderr_str).await;
            stderr_str
        } else {
            String::new()
        };
        
        Ok::<(std::process::ExitStatus, String), anyhow::Error>((status, stderr))
    }).await;
    
    match result {
        Ok(Ok((status, stderr))) => {
            if !status.success() {
                // Check if this might be a Tailscale SSH blocking issue
                if fqdn.contains(".ts.net") || fqdn.contains("100.") {
                    if stderr.contains("Connection refused") || stderr.contains("Connection timed out") || stderr.is_empty() {
                        eprintln!("{}", format!("⚠ SSH connection failed - Tailscale SSH may be disabled").yellow());
                        eprintln!("{}", format!("  Tailscale can block SSH connections if SSH access is not enabled.").yellow());
                        eprintln!("{}", format!("  To enable SSH via Tailscale:").yellow());
                        eprintln!("{}", format!("    1. Go to: https://login.tailscale.com/admin/settings/keys").yellow());
                        eprintln!("{}", format!("    2. Enable 'SSH' access for your machines").yellow());
                        eprintln!("{}", format!("    3. Or use ACLs to allow SSH: https://login.tailscale.com/admin/acls").yellow());
                        eprintln!();
                    }
                }
            }
            Ok(status.success())
        }
        Ok(Err(e)) => Err(e),
        Err(_) => {
            // Timeout occurred
            eprintln!("{}", format!("⚠ SSH connection test timed out after {:?}", timeout_duration).yellow());
            Ok(false)
        }
    }
}

pub fn cleanup_ssh(ssh_key: &Option<PathBuf>, config: &Config) -> Result<()> {
    if matches!(config.deploy_env, crate::config::DeployEnv::Ci) {
        if let Some(ref key) = ssh_key {
            std::fs::remove_file(key).ok();
        }
    }
    Ok(())
}
