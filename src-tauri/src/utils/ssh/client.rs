use crate::config::Config;
use anyhow::{Context, Result};
use colored::*;
use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Output};
use std::sync::Arc;

#[derive(Clone)]
pub struct SshClient {
    config: Arc<Config>,
    target: String,
    ssh_key: Option<PathBuf>,
}

impl SshClient {
    pub fn new(config: &Config, target: &str, ssh_key: &Option<PathBuf>) -> Self {
        Self {
            config: Arc::new(config.clone()),
            target: target.to_string(),
            ssh_key: ssh_key.clone(),
        }
    }

    pub fn execute(&self, command: &str) -> Result<Output> {
        let mut cmd = Command::new("ssh");
        cmd.arg("-o").arg("StrictHostKeyChecking=no");
        cmd.arg("-o").arg("ConnectTimeout=10");
        cmd.arg("-o").arg("BatchMode=yes"); // Disable password prompts - fail if key auth doesn't work

        if let Some(ref key) = self.ssh_key {
            cmd.arg("-i").arg(key);
            // Also add IdentitiesOnly to ensure only this key is used
            cmd.arg("-o").arg("IdentitiesOnly=yes");
        }

        cmd.arg(format!("{}@{}", self.config.ssh_user, self.target));
        // Pass command directly to SSH - SSH will execute it with the user's default shell
        // This avoids issues with sh -c argument parsing on Unraid
        cmd.arg(command);

        let output = cmd
            .output()
            .context(format!("Failed to execute SSH command on {}", self.target))?;

        Ok(output)
    }

    pub fn execute_success(&self, command: &str) -> Result<()> {
        let output = self.execute(command)?;
        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            let stdout = String::from_utf8_lossy(&output.stdout);
            anyhow::bail!(
                "SSH command failed on {}:\n  Command: {}\n  Exit code: {}\n  stderr: {}\n  stdout: {}",
                self.target,
                command,
                output.status.code().unwrap_or(-1),
                stderr,
                stdout
            );
        }
        Ok(())
    }

    pub fn copy_file(&self, local_path: &PathBuf, remote_path: &str) -> Result<()> {
        let mut cmd = Command::new("scp");
        cmd.arg("-o").arg("StrictHostKeyChecking=no");
        cmd.arg("-o").arg("ConnectTimeout=10");
        cmd.arg("-o").arg("BatchMode=yes"); // Disable password prompts - fail if key auth doesn't work

        if let Some(ref key) = self.ssh_key {
            cmd.arg("-i").arg(key);
            // Also add IdentitiesOnly to ensure only this key is used
            cmd.arg("-o").arg("IdentitiesOnly=yes");
        }

        cmd.arg(local_path);
        cmd.arg(format!(
            "{}@{}:{}",
            self.config.ssh_user, self.target, remote_path
        ));

        let output = match cmd.output() {
            Ok(output) => output,
            Err(e) => {
                eprintln!("{}", "  ✗ SCP command execution failed".red());
                eprintln!("{}", format!("  Error: {}", e).red());
                anyhow::bail!("Failed to execute SCP command: {}", e);
            }
        };

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            let stdout = String::from_utf8_lossy(&output.stdout);
            let exit_code = output.status.code().unwrap_or(-1);

            eprintln!("{}", "  ✗ SCP file copy failed".red());
            eprintln!("{}", format!("  Exit code: {}", exit_code).red());
            eprintln!("{}", format!("  Source: {}", local_path.display()).yellow());
            eprintln!(
                "{}",
                format!(
                    "  Destination: {}@{}:{}",
                    self.config.ssh_user, self.target, remote_path
                )
                .yellow()
            );
            std::io::stderr().flush().ok();
            if !stdout.trim().is_empty() {
                eprintln!("{}", format!("  stdout: {}", stdout).yellow());
            }
            if !stderr.trim().is_empty() {
                eprintln!("{}", format!("  stderr: {}", stderr).yellow());
            }
            std::io::stderr().flush().ok();

            // Check if this is a key authentication issue
            if stderr.contains("Permission denied")
                || stderr.contains("password")
                || stderr.contains("passphrase")
            {
                anyhow::bail!(
                    "SCP failed: SSH key authentication failed.\n\
                    The SSH key may not be copied to the server yet.\n\
                    \n\
                    To fix this, copy your SSH key to the server:\n\
                    {}\n\
                    \n\
                    Then try again.\n\
                    \n\
                    Error details: {}",
                    if let Some(ref key) = self.ssh_key {
                        format!(
                            "  ssh-copy-id -i {} {}@{}",
                            key.display(),
                            self.config.ssh_user,
                            self.target
                        )
                    } else {
                        format!("  ssh-copy-id {}@{}", self.config.ssh_user, self.target)
                    },
                    stderr
                );
            }

            anyhow::bail!(
                "SCP failed with exit code {}:\n  Command: scp {} {}@{}:{}\n  stdout: {}\n  stderr: {}",
                exit_code,
                local_path.display(),
                self.config.ssh_user,
                self.target,
                remote_path,
                stdout,
                stderr
            );
        }

        Ok(())
    }

    pub fn target(&self) -> &str {
        &self.target
    }
}
