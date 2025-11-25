// Dynamic configuration for Traefik file provider
// Routes non-Docker services through Traefik

use crate::utils::SshClient;
use anyhow::{Context, Result};
use colored::*;

/// Service configuration for routing through Traefik
#[derive(Debug, Clone)]
pub struct ServiceRoute {
    pub name: String,
    pub hostname: String,
    pub backend_ip: String,
    pub backend_port: u16,
}

impl ServiceRoute {
    pub fn new(name: &str, hostname: &str, backend_ip: &str, backend_port: u16) -> Self {
        Self {
            name: name.to_string(),
            hostname: hostname.to_string(),
            backend_ip: backend_ip.to_string(),
            backend_port,
        }
    }
}

/// Generate dynamic configuration for all services
/// Services are loaded from TRAEFIK_SERVICES environment variable
/// Format: NAME:IP:PORT:USE_HTTPS (comma-separated)
/// Example: kepler:10.10.10.10:14000:false,loki:10.10.10.100:8006:true
/// Hostname is constructed as {NAME}.{BASE_DOMAIN}
/// Returns an error if TRAEFIK_SERVICES is not set or empty
pub fn generate_dynamic_config() -> Result<Vec<(String, String)>> {
    let mut configs = Vec::new();

    // First, add the redirect-to-https middleware (required by all HTTP routers)
    configs.push((
        "middlewares.yaml".to_string(),
        generate_middlewares_config(),
    ));

    // Get base domain for constructing hostnames
    let base_domain = std::env::var("BASE_DOMAIN").context(
        "BASE_DOMAIN is required. Set it in Cargo.toml [package.metadata.kepler] or as an environment variable",
    )?;

    // Load services from environment variable - error if not set
    let services = load_services_from_env(&base_domain)
        .context("TRAEFIK_SERVICES environment variable must be set. Format: NAME:IP:PORT:USE_HTTPS (comma-separated)")?;

    if services.is_empty() {
        anyhow::bail!("TRAEFIK_SERVICES is set but contains no valid services. Format: NAME:IP:PORT:USE_HTTPS (comma-separated)");
    }

    for service in services {
        let config = generate_service_config(&service);
        configs.push((format!("{}.yaml", service.name), config));
    }

    Ok(configs)
}

/// Load services from TRAEFIK_SERVICES environment variable
/// Format: NAME:IP:PORT:USE_HTTPS (comma-separated)
/// Example: kepler:10.10.10.10:14000:false,loki:10.10.10.100:8006:true
/// Hostname is constructed as {NAME}.{BASE_DOMAIN}
fn load_services_from_env(base_domain: &str) -> Result<Vec<ServiceRoute>> {
    let services_str = std::env::var("TRAEFIK_SERVICES")
        .context("TRAEFIK_SERVICES environment variable not set")?;

    if services_str.trim().is_empty() {
        anyhow::bail!("TRAEFIK_SERVICES is empty");
    }

    let mut services = Vec::new();

    for service_str in services_str.split(',') {
        let service_str = service_str.trim();
        if service_str.is_empty() {
            continue;
        }

        let parts: Vec<&str> = service_str.split(':').collect();
        if parts.len() != 4 {
            anyhow::bail!(
                "Invalid service format: '{}'. Expected: NAME:IP:PORT:USE_HTTPS",
                service_str
            );
        }

        let name = parts[0].trim();
        let ip = parts[1].trim();
        let port = parts[2]
            .trim()
            .parse::<u16>()
            .with_context(|| format!("Invalid port in service '{}': {}", name, parts[2]))?;

        // Construct hostname from name and base domain
        let hostname = format!("{}.{}", name, base_domain);

        services.push(ServiceRoute::new(name, &hostname, ip, port));
    }

    Ok(services)
}

/// Generate middleware configuration (redirect-to-https)
fn generate_middlewares_config() -> String {
    let mut http_map = serde_yaml::Mapping::new();
    let mut middlewares_map = serde_yaml::Mapping::new();

    // redirect-to-https middleware
    // Structure: http.middlewares.redirect-to-https.redirectScheme.scheme=https, permanent=true
    let mut redirect_middleware = serde_yaml::Mapping::new();
    let mut redirect_scheme = serde_yaml::Mapping::new();
    redirect_scheme.insert(
        serde_yaml::Value::String("scheme".to_string()),
        serde_yaml::Value::String("https".to_string()),
    );
    redirect_scheme.insert(
        serde_yaml::Value::String("permanent".to_string()),
        serde_yaml::Value::Bool(true),
    );

    redirect_middleware.insert(
        serde_yaml::Value::String("redirectScheme".to_string()),
        serde_yaml::Value::Mapping(redirect_scheme),
    );

    middlewares_map.insert(
        serde_yaml::Value::String("redirect-to-https".to_string()),
        serde_yaml::Value::Mapping(redirect_middleware),
    );

    http_map.insert(
        serde_yaml::Value::String("middlewares".to_string()),
        serde_yaml::Value::Mapping(middlewares_map),
    );

    let mut root_map = serde_yaml::Mapping::new();
    root_map.insert(
        serde_yaml::Value::String("http".to_string()),
        serde_yaml::Value::Mapping(http_map),
    );

    serde_yaml::to_string(&serde_yaml::Value::Mapping(root_map)).unwrap_or_else(|_| "".to_string())
}

/// Generate Traefik dynamic configuration for a single service
fn generate_service_config(service: &ServiceRoute) -> String {
    // Determine backend scheme - use https for port 443, http for others
    // Traefik will terminate TLS, so we connect to backend with appropriate scheme
    let backend_scheme = if service.backend_port == 443 {
        "https"
    } else {
        "http"
    };
    let backend_url = format!(
        "{}://{}:{}",
        backend_scheme, service.backend_ip, service.backend_port
    );

    // Build complete configuration as YAML
    // Traefik file provider expects YAML format
    let mut http_map = serde_yaml::Mapping::new();

    // Routers
    let mut routers_map = serde_yaml::Mapping::new();

    // HTTP router (redirects to HTTPS)
    let mut http_router = serde_yaml::Mapping::new();
    http_router.insert(
        serde_yaml::Value::String("rule".to_string()),
        serde_yaml::Value::String(format!("Host(`{}`)", service.hostname)),
    );
    http_router.insert(
        serde_yaml::Value::String("entryPoints".to_string()),
        serde_yaml::Value::Sequence(vec![serde_yaml::Value::String("web".to_string())]),
    );
    // Reference the redirect-to-https middleware (defined in middlewares.yaml)
    // In file provider, middleware references don't need @file suffix
    http_router.insert(
        serde_yaml::Value::String("middlewares".to_string()),
        serde_yaml::Value::Sequence(vec![serde_yaml::Value::String(
            "redirect-to-https".to_string(),
        )]),
    );
    http_router.insert(
        serde_yaml::Value::String("service".to_string()),
        serde_yaml::Value::String(service.name.clone()),
    );

    routers_map.insert(
        serde_yaml::Value::String(format!("{}-http", service.name)),
        serde_yaml::Value::Mapping(http_router),
    );

    // HTTPS router
    let mut https_router = serde_yaml::Mapping::new();
    https_router.insert(
        serde_yaml::Value::String("rule".to_string()),
        serde_yaml::Value::String(format!("Host(`{}`)", service.hostname)),
    );
    https_router.insert(
        serde_yaml::Value::String("entryPoints".to_string()),
        serde_yaml::Value::Sequence(vec![serde_yaml::Value::String("websecure".to_string())]),
    );

    let mut tls_map = serde_yaml::Mapping::new();
    tls_map.insert(
        serde_yaml::Value::String("certResolver".to_string()),
        serde_yaml::Value::String("cloudflare".to_string()),
    );
    https_router.insert(
        serde_yaml::Value::String("tls".to_string()),
        serde_yaml::Value::Mapping(tls_map),
    );
    https_router.insert(
        serde_yaml::Value::String("service".to_string()),
        serde_yaml::Value::String(service.name.clone()),
    );

    routers_map.insert(
        serde_yaml::Value::String(format!("{}-https", service.name)),
        serde_yaml::Value::Mapping(https_router),
    );

    http_map.insert(
        serde_yaml::Value::String("routers".to_string()),
        serde_yaml::Value::Mapping(routers_map),
    );

    // Services
    let mut services_map = serde_yaml::Mapping::new();
    let mut service_config = serde_yaml::Mapping::new();
    let mut loadbalancer = serde_yaml::Mapping::new();
    let mut servers = serde_yaml::Sequence::new();

    let mut server = serde_yaml::Mapping::new();
    server.insert(
        serde_yaml::Value::String("url".to_string()),
        serde_yaml::Value::String(backend_url),
    );
    servers.push(serde_yaml::Value::Mapping(server));

    loadbalancer.insert(
        serde_yaml::Value::String("servers".to_string()),
        serde_yaml::Value::Sequence(servers),
    );

    service_config.insert(
        serde_yaml::Value::String("loadBalancer".to_string()),
        serde_yaml::Value::Mapping(loadbalancer),
    );

    services_map.insert(
        serde_yaml::Value::String(service.name.clone()),
        serde_yaml::Value::Mapping(service_config),
    );

    http_map.insert(
        serde_yaml::Value::String("services".to_string()),
        serde_yaml::Value::Mapping(services_map),
    );

    let mut root_map = serde_yaml::Mapping::new();
    root_map.insert(
        serde_yaml::Value::String("http".to_string()),
        serde_yaml::Value::Mapping(http_map),
    );

    // Convert to YAML string
    serde_yaml::to_string(&serde_yaml::Value::Mapping(root_map)).unwrap_or_else(|_| "".to_string())
}

/// Deploy dynamic configuration files to Traefik
/// Writes directly to /mnt/user/appdata/traefik/dynamic (bind mounted in container)
pub async fn deploy_dynamic_configs(ssh: &SshClient, _container_name: &str) -> Result<()> {
    println!(
        "{}",
        "Configuring Traefik routes for all services...".yellow()
    );

    let configs =
        generate_dynamic_config().context("Failed to generate Traefik dynamic configuration")?;

    // Traefik data directory (bind mounted in container at /etc/traefik/dynamic)
    let traefik_dynamic_dir = "/mnt/user/appdata/traefik/dynamic";

    // Ensure directory exists
    let mkdir_cmd = format!("install -d {}", traefik_dynamic_dir);
    ssh.execute_success(&mkdir_cmd)
        .context("Failed to create Traefik dynamic config directory")?;

    for (filename, config_content) in &configs {
        println!(
            "{}",
            format!("  Deploying route configuration: {}", filename).cyan()
        );

        // Write config file directly to Traefik data directory
        let config_file = format!("{}/{}", traefik_dynamic_dir, filename);
        let write_cmd = format!(
            "cat > {} << 'KEPLER_EOF'\n{}\nKEPLER_EOF",
            config_file, config_content
        );

        ssh.execute_success(&write_cmd)
            .with_context(|| format!("Failed to write dynamic config file: {}", filename))?;

        println!("{}", format!("  ✓ Deployed route: {}", filename).green());
    }

    println!(
        "{}",
        format!(
            "  ✓ Deployed {} route configuration(s) to {}",
            configs.len(),
            traefik_dynamic_dir
        )
        .green()
    );

    Ok(())
}
