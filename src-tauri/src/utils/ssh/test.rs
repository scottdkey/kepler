use crate::config::Config;
use anyhow::{Context, Result};
use colored::*;
use std::path::PathBuf;
use std::process::Stdio;
use tokio::process::Command as TokioCommand;

pub async fn test_ssh_connection(
    config: &Config,
    fqdn: &str,
    ssh_key: &Option<PathBuf>,
) -> Result<bool> {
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

        let mut child = cmd.spawn().context("Failed to spawn SSH command")?;

        let status = child
            .wait()
            .await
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
    })
    .await;

    match result {
        Ok(Ok((status, stderr))) => {
            if !status.success() {
                // Check if this might be a Tailscale SSH blocking issue
                if fqdn.contains(".ts.net") || fqdn.contains("100.") {
                    if stderr.contains("Connection refused")
                        || stderr.contains("Connection timed out")
                        || stderr.is_empty()
                    {
                        eprintln!(
                            "{}",
                            format!("⚠ SSH connection failed - Tailscale SSH may be disabled")
                                .yellow()
                        );
                        eprintln!("{}", format!("  Tailscale can block SSH connections if SSH access is not enabled.").yellow());
                        eprintln!("{}", format!("  To enable SSH via Tailscale:").yellow());
                        eprintln!(
                            "{}",
                            format!(
                                "    1. Go to: https://login.tailscale.com/admin/settings/keys"
                            )
                            .yellow()
                        );
                        eprintln!(
                            "{}",
                            format!("    2. Enable 'SSH' access for your machines").yellow()
                        );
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
            eprintln!(
                "{}",
                format!(
                    "⚠ SSH connection test timed out after {:?}",
                    timeout_duration
                )
                .yellow()
            );
            Ok(false)
        }
    }
}
