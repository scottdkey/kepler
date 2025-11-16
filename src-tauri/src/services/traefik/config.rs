// Traefik configuration helpers
use crate::config::Config;
use anyhow::Result;

/// Get Traefik IP address from config or environment
pub fn get_traefik_ip(config: &Config, server: &str) -> Result<String> {
    std::env::var("TRAEFIK_IP")
        .or_else(|_| {
            if let Some(server_ip) = config.get_local_ip(server) {
                let parts: Vec<&str> = server_ip.split('.').collect();
                if parts.len() == 4 {
                    if let Ok(last_octet) = parts[3].parse::<u8>() {
                        Ok(format!(
                            "{}.{}.{}.{}",
                            parts[0],
                            parts[1],
                            parts[2],
                            last_octet + 1
                        ))
                    } else {
                        Ok(server_ip)
                    }
                } else {
                    Ok(server_ip)
                }
            } else {
                Err(std::env::VarError::NotPresent)
            }
        })
        .unwrap_or_else(|_| "10.10.10.131".to_string())
        .pipe(Ok)
}

/// Get Traefik subnet from IP or environment
pub fn get_traefik_subnet(traefik_ip: &str) -> String {
    std::env::var("TRAEFIK_SUBNET").unwrap_or_else(|_| {
        let parts: Vec<&str> = traefik_ip.split('.').collect();
        if parts.len() == 4 {
            format!("{}.{}.{}.0/24", parts[0], parts[1], parts[2])
        } else {
            "10.10.10.0/24".to_string()
        }
    })
}

/// Create Traefik environment file content
pub fn create_traefik_env(
    config: &Config,
    traefik_ip: &str,
    interface: &str,
    subnet: &str,
    remote_hosts: &[(String, String)],
) -> Result<String> {
    let mut env_content = format!(
        "TRAEFIK_IP={}\nTRAEFIK_INTERFACE={}\nTRAEFIK_SUBNET={}\nACME_EMAIL={}\n",
        traefik_ip, interface, subnet, config.traefik_acme_email
    );

    if !remote_hosts.is_empty() {
        let endpoints_str = remote_hosts
            .iter()
            .map(|(name, endpoint)| format!("{}:{}", name, endpoint))
            .collect::<Vec<_>>()
            .join(",");
        env_content.push_str(&format!("REMOTE_DOCKER_HOSTS={}\n", endpoints_str));
    }

    Ok(env_content)
}

// Helper trait for pipe operations
trait Pipe: Sized {
    fn pipe<F, R>(self, f: F) -> R
    where
        F: FnOnce(Self) -> R,
    {
        f(self)
    }
}
impl<T> Pipe for T {}
