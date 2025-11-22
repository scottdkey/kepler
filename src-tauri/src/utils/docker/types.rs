/// Docker Compose command type
#[derive(Debug, Clone)]
pub enum DockerComposeCommand {
    Plugin,     // docker compose
    Standalone, // docker-compose
}

