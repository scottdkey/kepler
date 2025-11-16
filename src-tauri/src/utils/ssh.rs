use crate::config::Config;
use anyhow::{Context, Result};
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
        cmd.arg("bash");
        cmd.arg("-c");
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
            anyhow::bail!("SSH command failed on {}: {}", self.target, stderr);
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

        let output = cmd
            .output()
            .context(format!("Failed to copy file to {}", self.target))?;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            let stdout = String::from_utf8_lossy(&output.stdout);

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

            anyhow::bail!("SCP failed: {}\n{}", stderr, stdout);
        }

        Ok(())
    }

    pub fn target(&self) -> &str {
        &self.target
    }
}
