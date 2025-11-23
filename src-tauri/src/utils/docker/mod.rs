pub mod compose;
pub mod compose_prepare;
pub mod container_manager;
pub mod deploy;
pub mod docker_build;
pub mod helpers;
pub mod manager;
pub mod network;
pub mod types;

pub use compose::{compose_down, compose_up, ensure_docker_compose};
pub use compose_prepare::{prepare_non_unraid_compose_yaml, prepare_unraid_compose_yaml};
pub use container_manager::{is_unraid_docker_host, ContainerManager};
pub use deploy::{deploy_stack, DeployOptions};
pub use docker_build::build_and_push_docker_image;
pub use manager::DockerManager;
pub use network::{create_macvlan_network, create_network, remove_network};
pub use types::DockerComposeCommand;

// Re-export for backward compatibility
impl DockerManager {
    pub async fn ensure_docker_compose(&self) -> anyhow::Result<DockerComposeCommand> {
        compose::ensure_docker_compose(self.ssh()).await
    }

    pub async fn compose_down(
        &self,
        compose_cmd: &DockerComposeCommand,
        file: &str,
    ) -> anyhow::Result<()> {
        compose::compose_down(self.ssh(), compose_cmd, file).await
    }

    pub async fn compose_up(
        &self,
        compose_cmd: &DockerComposeCommand,
        file: &str,
        env_file: Option<&str>,
    ) -> anyhow::Result<()> {
        compose::compose_up(self.ssh(), compose_cmd, file, env_file).await
    }

    pub async fn create_network(&self, name: &str) -> anyhow::Result<()> {
        network::create_network(self.ssh(), name).await
    }

    pub async fn remove_network(&self, name: &str) -> anyhow::Result<()> {
        network::remove_network(self.ssh(), name).await
    }
}
