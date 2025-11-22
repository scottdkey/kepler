use crate::config::Config;
use anyhow::Result;
use std::path::PathBuf;

pub fn cleanup_ssh(ssh_key: &Option<PathBuf>, config: &Config) -> Result<()> {
    if matches!(config.deploy_env, crate::config::DeployEnv::Ci) {
        if let Some(ref key) = ssh_key {
            std::fs::remove_file(key).ok();
        }
    }
    Ok(())
}
