// Network service for DNS resolution and Docker network management
pub mod docker_network;
pub mod resolver;

pub use docker_network::DockerNetworkManager;
pub use resolver::{resolve_hostname, try_resolve_dns, ResolvedTarget};
