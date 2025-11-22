use crate::utils::SshClient;
use anyhow::Result;

/// Docker management utilities (used by ContainerManager for non-Unraid servers)
pub struct DockerManager {
    ssh: SshClient,
}

impl DockerManager {
    pub fn new(ssh: SshClient) -> Self {
        Self { ssh }
    }

    pub fn ssh(&self) -> &SshClient {
        &self.ssh
    }

    pub async fn check_docker(&self) -> Result<bool> {
        let output = self.ssh.execute("command -v docker >/dev/null 2>&1")?;
        Ok(output.status.success())
    }
}
