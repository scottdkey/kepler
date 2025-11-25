// Deployment module for Debian VMs
use crate::config::Config;
use crate::utils::SshClient;
use anyhow::{Context, Result};
use colored::*;
use tokio::io::AsyncWriteExt;
use tokio::process::Command;

/// Simple spinner for loading indicators
struct Spinner {
    frames: Vec<&'static str>,
    current: usize,
}

impl Spinner {
    fn new() -> Self {
        Self {
            frames: vec!["⠋", "⠙", "⠹", "⠸", "⠼", "⠴", "⠦", "⠧", "⠇", "⠏"],
            current: 0,
        }
    }

    fn next(&mut self) -> &'static str {
        let frame = self.frames[self.current];
        self.current = (self.current + 1) % self.frames.len();
        frame
    }
}

/// Start a spinner task that updates continuously
fn start_spinner(message: String) -> tokio::task::JoinHandle<()> {
    tokio::spawn(async move {
        let mut spinner = Spinner::new();
        loop {
            let frame = spinner.next();
            print!("\r{} {} ", frame, message);
            use std::io::Write;
            std::io::stdout().flush().ok();
            tokio::time::sleep(tokio::time::Duration::from_millis(100)).await;
        }
    })
}

/// Stop the spinner and print success message
fn stop_spinner(handle: tokio::task::JoinHandle<()>, message: &str) {
    handle.abort();
    // Clear the spinner line and show completion symbol
    print!("\r{} {} ", "✓".green(), message.green());
    use std::io::Write;
    std::io::stdout().flush().ok();
    println!(); // Move to next line
}

/// Deploy a Debian VM with Docker, Docker Compose, and Portainer server
pub async fn deploy_vm(config: &Config, host: &str, username: &str, password: &str) -> Result<()> {
    println!("{}", format!("Deploying to {}...", host).yellow());
    println!();

    // Resolve hostname to IP address (use IP from config if available, otherwise try to resolve)
    let ssh_target = config
        .get_local_ip(host)
        .or_else(|| {
            // If host is already an IP address, use it directly
            if host.parse::<std::net::IpAddr>().is_ok() {
                Some(host.to_string())
            } else {
                None
            }
        })
        .unwrap_or_else(|| {
            // Fallback: try to resolve hostname, or use hostname as-is
            host.to_string()
        });

    let mut installed_services: Vec<String> = Vec::new();

    // Install SSH key using password authentication
    let spinner_handle = start_spinner("Installing SSH key".to_string());
    install_ssh_key(config, &ssh_target, username, password).await?;
    stop_spinner(spinner_handle, "SSH key installed");

    // Create SSH client (now using key auth)
    let ssh_key = crate::utils::setup_ssh(config)?;
    let ssh = SshClient::new(config, &ssh_target, &ssh_key);

    // Configure passwordless sudo (if needed)
    let spinner_handle = start_spinner("Configuring passwordless sudo".to_string());
    configure_passwordless_sudo(&ssh, username, password, &ssh_target).await?;
    stop_spinner(spinner_handle, "Passwordless sudo configured");

    // Update system
    let spinner_handle = start_spinner("Updating system packages".to_string());
    update_system(&ssh, password).await?;
    stop_spinner(spinner_handle, "System updated");

    // Install Docker
    let spinner_handle = start_spinner("Installing Docker".to_string());
    install_docker(&ssh, password).await?;
    installed_services.push("Docker".to_string());
    stop_spinner(spinner_handle, "Docker installed");

    // Install Docker Compose
    let spinner_handle = start_spinner("Installing Docker Compose".to_string());
    install_docker_compose(&ssh, password).await?;
    installed_services.push("Docker Compose".to_string());
    stop_spinner(spinner_handle, "Docker Compose installed");

    // Install Portainer server
    let spinner_handle = start_spinner("Installing Portainer server".to_string());
    install_portainer_server(&ssh, password, config).await?;
    installed_services.push(format!("Portainer server (http://{}:9000)", ssh_target));
    stop_spinner(spinner_handle, "Portainer server installed");

    // Deploy Caddy if this is the Caddy server
    let mut exposed_services: Vec<String> = Vec::new();
    if let Some(caddy_server) = &config.caddy_server {
        if caddy_server == host {
            let spinner_handle = start_spinner("Deploying Caddy reverse proxy".to_string());
            // Use internal deploy function to avoid recursion (skip provisioning check)
            crate::services::caddy::CaddyService::deploy_caddy_internal(config, caddy_server)
                .await?;
            stop_spinner(spinner_handle, "Caddy deployed");

            // Extract exposed services from Caddyfile
            let caddyfile_path = if config.is_unraid(caddy_server) {
                "/mnt/user/appdata/caddy/Caddyfile"
            } else {
                "/opt/caddy/Caddyfile"
            };

            let extract_cmd = format!(
                "grep -E '^[a-zA-Z0-9.-]+\\.{}' {} 2>/dev/null | grep -v '^#' | sed 's/{{.*//' | sed 's/#.*//' | sed 's/^[[:space:]]*//' | sed 's/[[:space:]]*$//' | sort -u || true",
                config.base_domain.replace(".", "\\."),
                caddyfile_path
            );

            let domains_output = ssh.execute(&extract_cmd)?;
            let domains_str = String::from_utf8_lossy(&domains_output.stdout);
            for domain in domains_str.lines() {
                let domain = domain.trim();
                if !domain.is_empty() {
                    exposed_services.push(format!("https://{}", domain));
                }
            }
        }
    }

    println!();
    println!("{}", "✓ Deployment complete!".green());
    println!();
    println!("{}", "Installed services:".cyan());
    for service in &installed_services {
        println!("  • {}", service);
    }
    println!();
    println!("{}", "Access information:".cyan());
    println!("  • SSH: ssh {}@{}", username, ssh_target);
    if installed_services.iter().any(|s| s.contains("Portainer")) {
        println!("  • Portainer: http://{}:9000", ssh_target);
        println!("  • Edge agents: http://{}:8000", ssh_target);
    }
    if !exposed_services.is_empty() {
        println!();
        println!("{}", "Exposed services via Caddy:".cyan());
        for service in &exposed_services {
            println!("  • {}", service);
        }
    }
    Ok(())
}

/// Install SSH key using password authentication
async fn install_ssh_key(
    config: &Config,
    host: &str,
    username: &str,
    password: &str,
) -> Result<()> {
    // Get the SSH public key
    let ssh_key = crate::utils::setup_ssh(config)?;
    let pub_key_path = ssh_key
        .as_ref()
        .and_then(|k| {
            let pub_key = k.with_extension("pub");
            if pub_key.exists() {
                Some(pub_key)
            } else {
                None
            }
        })
        .context("SSH public key not found. Please generate one with: ssh-keygen -t rsa")?;

    let pub_key_content =
        std::fs::read_to_string(&pub_key_path).context("Failed to read SSH public key")?;

    // Use sshpass to install the key (if available) or prompt for password
    let install_script = format!(
        r#"
# Ensure .ssh directory exists
mkdir -p ~/.ssh
chmod 700 ~/.ssh

# Add key to authorized_keys if not already present
if ! grep -Fxq "{}" ~/.ssh/authorized_keys 2>/dev/null; then
    echo "{}" >> ~/.ssh/authorized_keys
    chmod 600 ~/.ssh/authorized_keys
    echo "SSH key installed successfully"
else
    echo "SSH key already installed"
fi
"#,
        pub_key_content.trim(),
        pub_key_content.trim()
    );

    // Try using sshpass if available, otherwise use expect
    let mut cmd = Command::new("sshpass");
    cmd.arg("-p").arg(password);
    cmd.arg("ssh");
    cmd.arg("-o").arg("StrictHostKeyChecking=no");
    cmd.arg("-o").arg("UserKnownHostsFile=/dev/null");
    cmd.arg("-o").arg("ConnectTimeout=10");
    cmd.arg(format!("{}@{}", username, host));
    cmd.arg("bash").arg("-s"); // -s reads from stdin until EOF

    cmd.stdin(std::process::Stdio::piped());
    cmd.stdout(std::process::Stdio::piped());
    cmd.stderr(std::process::Stdio::piped());

    use crate::utils::wait_for_process_with_timeout;
    let mut child = cmd.spawn().context("Failed to spawn sshpass command. Install it with: brew install hudochenkov/sshpass/sshpass (macOS) or apt-get install sshpass (Linux)")?;

    // Write script to stdin and close it immediately
    {
        let mut stdin = child.stdin.take().context("Failed to open stdin")?;
        stdin.write_all(install_script.as_bytes()).await?;
        stdin.flush().await?;
        // Drop stdin to close the pipe, signaling EOF to bash
    }

    // Wait for command with timeout and signal handling
    let status = wait_for_process_with_timeout(
        child,
        "sshpass install",
        std::time::Duration::from_secs(300), // 5 minutes for SSH key installation
    )
    .await?;

    // For compatibility, create a mock output
    let output = std::process::Output {
        status,
        stdout: vec![],
        stderr: vec![],
    };
    if !output.status.success() {
        // Fallback: try with expect script
        println!("{}", "  ⚠ sshpass failed, trying expect...".yellow());
        return install_ssh_key_with_expect(config, host, username, password).await;
    }

    Ok(())
}

/// Fallback: Install SSH key using expect
async fn install_ssh_key_with_expect(
    config: &Config,
    host: &str,
    username: &str,
    password: &str,
) -> Result<()> {
    let ssh_key = crate::utils::setup_ssh(config)?;
    let pub_key_path = ssh_key
        .as_ref()
        .and_then(|k| {
            let pub_key = k.with_extension("pub");
            if pub_key.exists() {
                Some(pub_key)
            } else {
                None
            }
        })
        .context("SSH public key not found")?;

    // Create expect script
    let expect_script = format!(
        r#"
#!/usr/bin/expect -f
set timeout 30
spawn ssh-copy-id -f -i {} {}@{}
expect {{
    "password:" {{
        send "{}\r"
        exp_continue
    }}
    "yes/no" {{
        send "yes\r"
        exp_continue
    }}
    eof
}}
"#,
        pub_key_path.display(),
        username,
        host,
        password
    );

    // Write expect script to temp file
    let temp_expect = std::env::temp_dir().join(format!("install_ssh_{}.exp", std::process::id()));
    std::fs::write(&temp_expect, expect_script)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&temp_expect, std::fs::Permissions::from_mode(0o755))?;
    }

    // Run expect script
    let output = Command::new(&temp_expect).output().await.unwrap();

    // Cleanup
    let _ = std::fs::remove_file(&temp_expect);

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        let stdout = String::from_utf8_lossy(&output.stdout);
        anyhow::bail!(
            "Failed to install SSH key.\n  Command: ssh-copy-id -i {} {}@{}\n  stderr: {}\n  stdout: {}\n\nPlease run manually:\n  ssh-copy-id -i {} {}@{}",
            pub_key_path.display(),
            username,
            host,
            stderr,
            stdout,
            pub_key_path.display(),
            username,
            host
        );
    }

    Ok(())
}

/// Configure passwordless sudo using expect script
async fn configure_sudo_with_expect(
    _ssh: &SshClient,
    username: &str,
    password: &str,
    host: &str,
    sudo_config: &str,
) -> Result<()> {
    // Get SSH key from config (since ssh_key field is private)
    // Try to load config, but create minimal one if it fails (for SSH key path only)
    let config = crate::config::Config::load().unwrap_or_else(|_| {
        let base_domain =
            std::env::var("BASE_DOMAIN").unwrap_or_else(|_| "example.com".to_string());
        crate::config::create_minimal_config(
            Some(username.to_string()),
            Some(base_domain),
            None,
            None,
            None,
            None,
            9000, // portainer_port (default)
        )
    });
    let ssh_key = crate::utils::setup_ssh(&config)?;
    let ssh_key_path = if let Some(ref key) = ssh_key {
        format!("-i {}", key.display())
    } else {
        String::new()
    };

    // Create expect script
    let expect_script = format!(
        r#"
#!/usr/bin/expect -f
set timeout 30
spawn ssh {} -o StrictHostKeyChecking=no {}@{}
expect {{
    "$ " {{
        send "echo '{}' | sudo -S bash -c 'echo \"{}\" > /etc/sudoers.d/{} && chmod 0440 /etc/sudoers.d/{}\r'\r"
        expect "$ "
        send "exit\r"
        exp_continue
    }}
    eof
}}
"#,
        ssh_key_path, username, host, password, sudo_config, username, username
    );

    // Write expect script to temp file
    let temp_expect =
        std::env::temp_dir().join(format!("configure_sudo_{}.exp", std::process::id()));
    std::fs::write(&temp_expect, expect_script)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&temp_expect, std::fs::Permissions::from_mode(0o755))?;
    }

    // Run expect script
    let output = std::process::Command::new(&temp_expect).output()?;

    // Cleanup
    let _ = std::fs::remove_file(&temp_expect);

    if output.status.success() {
        println!("{}", "  ✓ Passwordless sudo configured via expect".green());
        Ok(())
    } else {
        println!(
            "{}",
            "  ⚠ Failed to configure passwordless sudo automatically".yellow()
        );
        println!("{}", format!("  Please run manually: echo '{} ALL=(ALL) NOPASSWD: ALL' | sudo tee /etc/sudoers.d/{}", username, username).cyan());
        Ok(())
    }
}

/// Configure passwordless sudo for the user
async fn configure_passwordless_sudo(
    ssh: &SshClient,
    username: &str,
    password: &str,
    host: &str,
) -> Result<()> {
    // Check if user already has passwordless sudo
    let check_cmd = "sudo -n true 2>&1";
    let check_output = ssh.execute(check_cmd)?;
    if check_output.status.success() {
        println!("{}", "  Passwordless sudo already configured".yellow());
        return Ok(());
    }

    // Configure passwordless sudo using expect
    let sudo_config = format!("{} ALL=(ALL) NOPASSWD: ALL", username);
    println!(
        "{}",
        "  Attempting to configure passwordless sudo via expect...".yellow()
    );
    configure_sudo_with_expect(ssh, username, password, host, &sudo_config).await?;

    Ok(())
}

/// Update system packages
async fn update_system(ssh: &SshClient, password: &str) -> Result<()> {
    // Clean up any malformed docker.list file from previous failed attempts
    let cleanup_cmd = format!("printf '%s\\n' '{}' | sudo -S rm -f /etc/apt/sources.list.d/docker.list 2>/dev/null || true", password);
    ssh.execute(&cleanup_cmd)?; // Don't fail if file doesn't exist

    let commands = vec![
        "apt-get update",
        "apt-get upgrade -y",
        "apt-get install -y curl wget git ca-certificates gnupg lsb-release",
    ];

    for cmd in commands {
        // Use printf to avoid shell interpretation issues with special characters in password
        let sudo_cmd = format!("printf '%s\\n' '{}' | sudo -S {}", password, cmd);
        ssh.execute_success(&sudo_cmd)
            .with_context(|| format!("Failed to execute: {}", cmd))?;
    }

    Ok(())
}

/// Install Docker
async fn install_docker(ssh: &SshClient, password: &str) -> Result<()> {
    // Check if Docker is already installed
    let check_docker = ssh.execute("command -v docker")?;
    let docker_installed = check_docker.status.success();

    if docker_installed {
        println!(
            "{}",
            "  Docker already installed, checking configuration...".yellow()
        );

        // Check if Docker API version override is configured (needed for Docker 29+ compatibility with Portainer)
        let override_check = ssh.execute("test -f /etc/systemd/system/docker.service.d/override.conf && grep -q DOCKER_MIN_API_VERSION /etc/systemd/system/docker.service.d/override.conf && echo configured || echo not_configured")?;
        let override_status_str = String::from_utf8_lossy(&override_check.stdout);
        let override_status = override_status_str.trim();

        if override_status != "configured" {
            println!(
                "{}",
                "  Configuring Docker API version for Portainer compatibility...".cyan()
            );

            // Configure Docker API version compatibility for Portainer
            let configure_api = format!(
                r#"
printf '%s\n' '{}' | sudo -S mkdir -p /etc/systemd/system/docker.service.d
printf '%s\n' '{}' | sudo -S tee /etc/systemd/system/docker.service.d/override.conf > /dev/null << 'EOF'
[Service]
Environment=DOCKER_MIN_API_VERSION=1.24
EOF
printf '%s\n' '{}' | sudo -S systemctl daemon-reload
printf '%s\n' '{}' | sudo -S systemctl restart docker
"#,
                password, password, password, password
            );
            ssh.execute_success(&format!("bash -c '{}'", configure_api))?;
            println!("{}", "  ✓ Docker API version configured".green());
        }

        return Ok(());
    }

    // Install Docker using official installation script (simpler and more reliable)
    // The script handles GPG keys and repository setup automatically
    let install_script = format!(
        r#"
# Clean up any previous failed installations
printf '%s\n' '{}' | sudo -S rm -f /etc/apt/sources.list.d/docker.list 2>/dev/null || true
printf '%s\n' '{}' | sudo -S rm -rf /etc/apt/keyrings/docker.gpg 2>/dev/null || true

# Use Docker's official installation script
curl -fsSL https://get.docker.com -o /tmp/get-docker.sh
printf '%s\n' '{}' | sudo -S sh /tmp/get-docker.sh
rm -f /tmp/get-docker.sh

# Configure Docker API version compatibility for Portainer
# Docker 29+ has API compatibility issues with Portainer, so set minimum API version
printf '%s\n' '{}' | sudo -S mkdir -p /etc/systemd/system/docker.service.d
printf '%s\n' '{}' | sudo -S tee /etc/systemd/system/docker.service.d/override.conf > /dev/null << 'EOF'
[Service]
Environment=DOCKER_MIN_API_VERSION=1.24
EOF

# Reload systemd and restart Docker to apply the API version setting
printf '%s\n' '{}' | sudo -S systemctl daemon-reload
printf '%s\n' '{}' | sudo -S systemctl restart docker

# Start and enable Docker
printf '%s\n' '{}' | sudo -S systemctl enable docker

# Add user to docker group (if not root)
if [ "$(id -u)" != "0" ]; then
    printf '%s\n' '{}' | sudo -S usermod -aG docker $USER
fi
"#,
        password, password, password, password, password, password, password, password, password
    );

    ssh.execute_success(&format!("bash -c '{}'", install_script))?;

    Ok(())
}

/// Install Docker Compose (standalone, as fallback)
async fn install_docker_compose(ssh: &SshClient, password: &str) -> Result<()> {
    // Check if docker compose plugin is available
    let check_plugin = ssh.execute("docker compose version")?;
    if check_plugin.status.success() {
        println!("{}", "  Docker Compose plugin already available".yellow());
        return Ok(());
    }

    // Check if standalone docker-compose is available
    let check_standalone = ssh.execute("docker-compose version")?;
    if check_standalone.status.success() {
        println!(
            "{}",
            "  Docker Compose standalone already available".yellow()
        );
        return Ok(());
    }

    // Install standalone docker-compose
    let install_script = format!(
        r#"
DOCKER_COMPOSE_VERSION=$(curl -s https://api.github.com/repos/docker/compose/releases/latest | grep 'tag_name' | cut -d\" -f4)
printf '%s\n' '{}' | sudo -S curl -L "https://github.com/docker/compose/releases/download/${{DOCKER_COMPOSE_VERSION}}/docker-compose-$(uname -s)-$(uname -m)" -o /usr/local/bin/docker-compose
printf '%s\n' '{}' | sudo -S chmod +x /usr/local/bin/docker-compose
"#,
        password, password
    );

    ssh.execute_success(&format!("bash -c '{}'", install_script))?;

    Ok(())
}

/// Install Portainer server
async fn install_portainer_server(ssh: &SshClient, password: &str, config: &Config) -> Result<()> {
    // Check if Portainer server is already running
    let check_server = ssh.execute("docker ps --filter 'name=portainer' --format '{{.Names}}'")?;
    let server_running = String::from_utf8_lossy(&check_server.stdout);
    let server_running = server_running.trim();
    let is_running = !server_running.is_empty();

    if is_running {
        // Stop Portainer gracefully to preserve data
        let stop_cmd = format!(
            "cd /opt/portainer && printf '%s\\n' '{}' | sudo -S docker compose stop",
            password
        );
        ssh.execute_success(&stop_cmd)?;
    }

    // Fix Docker socket permissions (ensure docker group has access)
    let fix_socket_cmd = format!(
        "printf '%s\\n' '{}' | sudo -S chmod 666 /var/run/docker.sock 2>/dev/null || printf '%s\\n' '{}' | sudo -S chgrp docker /var/run/docker.sock && printf '%s\\n' '{}' | sudo -S chmod 660 /var/run/docker.sock",
        password, password, password
    );
    let _ = ssh.execute(&fix_socket_cmd); // Don't fail if socket doesn't exist yet

    // Ensure user is in docker group and refresh group membership
    let refresh_groups_cmd = format!(
        "printf '%s\\n' '{}' | sudo -S usermod -aG docker $USER && newgrp docker || true",
        password
    );
    let _ = ssh.execute(&refresh_groups_cmd); // This might not work in non-interactive shell, but we try

    // Get backup directory from config (default to /opt/backups if not set)
    let backup_dir = config.backup_dir.as_deref().unwrap_or("/opt/backups");

    // Create backup directory if it doesn't exist
    let mkdir_backup_cmd = format!(
        "printf '%s\\n' '{}' | sudo -S mkdir -p {}",
        password, backup_dir
    );
    ssh.execute_success(&mkdir_backup_cmd)?;
    let chown_backup_cmd = format!(
        "printf '%s\\n' '{}' | sudo -S chown $USER:$USER {}",
        password, backup_dir
    );
    ssh.execute_success(&chown_backup_cmd)?;

    // Ensure Docker socket is accessible (fix permissions)
    // Portainer runs as root in container, but socket must be readable
    let fix_socket_final = format!(
        "printf '%s\\n' '{}' | sudo -S chgrp docker /var/run/docker.sock && printf '%s\\n' '{}' | sudo -S chmod 666 /var/run/docker.sock",
        password, password
    );
    let fix_result = ssh.execute(&fix_socket_final)?;
    if !fix_result.status.success() {
        eprintln!(
            "{}",
            "  ⚠ Warning: Could not set Docker socket permissions".yellow()
        );
    } else {
        println!("{}", "  ✓ Docker socket permissions configured".green());
    }

    // Create Portainer server compose file with backup volume mount
    // Portainer runs as root (default) which can access the socket
    // The socket is mounted read-only for security
    let server_compose = format!(
        r#"
version: '3.8'
services:
  portainer:
    image: portainer/portainer-ce:latest
    container_name: portainer
    restart: always
    volumes:
      - /var/run/docker.sock:/var/run/docker.sock:ro
      - portainer_data:/data
      - {}:/backups:rw
    ports:
      - "9000:9000"  # HTTP port
      - "8000:8000"  # Edge agent port
    networks:
      - portainer_network
    security_opt:
      - no-new-privileges:true
volumes:
  portainer_data:
networks:
  portainer_network:
    driver: bridge
"#,
        backup_dir
    );

    // Write compose file
    let mkdir_cmd = format!(
        "printf '%s\\n' '{}' | sudo -S mkdir -p /opt/portainer",
        password
    );
    ssh.execute_success(&mkdir_cmd)?;
    let chown_cmd = format!(
        "printf '%s\\n' '{}' | sudo -S chown $USER:$USER /opt/portainer",
        password
    );
    ssh.execute_success(&chown_cmd)?;
    let delimiter = format!("PORTAINER_COMPOSE_{}", std::process::id());
    let write_cmd = format!(
        "cat > /opt/portainer/docker-compose.yml << '{}'\n{}\n{}",
        delimiter, server_compose, delimiter
    );
    ssh.execute_success(&write_cmd)?;

    // Start or restart Portainer server (may need sudo for docker commands if user not in docker group yet)
    // Using up -d will start if stopped, or recreate if already exists (preserving volumes)
    let start_cmd = format!(
        "cd /opt/portainer && printf '%s\\n' '{}' | sudo -S docker compose up -d",
        password
    );
    ssh.execute_success(&start_cmd)?;

    // Wait for container to start
    tokio::time::sleep(tokio::time::Duration::from_secs(3)).await;

    // Verify Portainer is running
    let check_running =
        ssh.execute("docker ps --filter 'name=portainer' --format '{{.Status}}'")?;
    let status = String::from_utf8_lossy(&check_running.stdout);
    if status.trim().is_empty() {
        // Check if container exists but isn't running
        let check_exists =
            ssh.execute("docker ps -a --filter 'name=portainer' --format '{{.Status}}'")?;
        let exists_status = String::from_utf8_lossy(&check_exists.stdout);
        if !exists_status.trim().is_empty() {
            // Container exists but not running - check logs
            let logs_cmd = "docker logs portainer --tail 20 2>&1";
            let logs_output = ssh.execute(logs_cmd)?;
            let logs = String::from_utf8_lossy(&logs_output.stdout);
            eprintln!(
                "{}",
                "  ⚠ Portainer container exists but is not running".yellow()
            );
            eprintln!(
                "{}",
                format!("  Container status: {}", exists_status.trim()).yellow()
            );
            if !logs.trim().is_empty() {
                eprintln!("{}", format!("  Recent logs:\n{}", logs).yellow());
            }
            // Try to start it
            let restart_cmd = format!(
                "cd /opt/portainer && printf '%s\\n' '{}' | sudo -S docker compose up -d",
                password
            );
            ssh.execute_success(&restart_cmd)?;
            tokio::time::sleep(tokio::time::Duration::from_secs(3)).await;
        } else {
            anyhow::bail!("Portainer container failed to start. Check Docker logs.");
        }
    }

    // Wait a bit more for Portainer to be ready
    tokio::time::sleep(tokio::time::Duration::from_secs(5)).await;

    // Check Portainer logs for Docker connection errors
    let logs_cmd = "docker logs portainer --tail 50 2>&1";
    let logs_output = ssh.execute(logs_cmd)?;
    let logs = String::from_utf8_lossy(&logs_output.stdout);

    // Check for common Docker connection errors in Portainer logs
    if logs.contains("Cannot connect to the Docker daemon")
        || logs.contains("permission denied")
        || logs.contains("dial unix /var/run/docker.sock: connect: permission denied")
        || logs.contains("failed to initialize Portainer")
    {
        eprintln!(
            "{}",
            "  ⚠ Portainer cannot connect to Docker daemon".yellow()
        );
        eprintln!("{}", "  Checking Docker socket permissions...".yellow());

        // Check socket permissions
        let socket_check = ssh.execute("ls -la /var/run/docker.sock")?;
        let socket_info = String::from_utf8_lossy(&socket_check.stdout);
        eprintln!(
            "{}",
            format!("  Socket info: {}", socket_info.trim()).cyan()
        );

        // Try to fix socket permissions - make it world-readable so Portainer root can access it
        let fix_socket_cmd = format!(
            "printf '%s\\n' '{}' | sudo -S chmod 666 /var/run/docker.sock",
            password
        );
        let fix_output = ssh.execute(&fix_socket_cmd)?;
        if fix_output.status.success() {
            eprintln!("{}", "  ✓ Docker socket permissions fixed".green());
            // Restart Portainer to pick up the new permissions
            let restart_cmd = format!(
                "cd /opt/portainer && printf '%s\\n' '{}' | sudo -S docker compose restart",
                password
            );
            ssh.execute_success(&restart_cmd)?;
            tokio::time::sleep(tokio::time::Duration::from_secs(5)).await;

            // Check logs again
            let logs_check = ssh.execute("docker logs portainer --tail 20 2>&1")?;
            let logs_after = String::from_utf8_lossy(&logs_check.stdout);
            if logs_after.contains("Cannot connect") || logs_after.contains("permission denied") {
                eprintln!(
                    "{}",
                    "  ⚠ Portainer still cannot connect after restart".yellow()
                );
                eprintln!("{}", "  Recent logs:".yellow());
                eprintln!("{}", logs_after);
                eprintln!(
                    "{}",
                    "  You may need to manually verify Docker socket permissions:".yellow()
                );
                eprintln!("{}", "    sudo chmod 666 /var/run/docker.sock".cyan());
            } else {
                println!("{}", "  ✓ Portainer can now connect to Docker".green());
            }
        } else {
            eprintln!(
                "{}",
                "  ⚠ Could not fix Docker socket permissions automatically".yellow()
            );
            eprintln!("{}", "  Recent Portainer logs:".yellow());
            eprintln!("{}", logs);
        }
    } else {
        println!("{}", "  ✓ Portainer started successfully".green());
    }

    // Verify Portainer is responding (check if port is listening)
    let port_check = ssh.execute("netstat -tln 2>/dev/null | grep ':9000' || ss -tln 2>/dev/null | grep ':9000' || echo 'not_listening'")?;
    let port_status = String::from_utf8_lossy(&port_check.stdout);
    if port_status.contains("not_listening") || port_status.trim().is_empty() {
        eprintln!(
            "{}",
            "  ⚠ Portainer port 9000 is not listening yet".yellow()
        );
        eprintln!(
            "{}",
            "  This may be normal - Portainer may still be starting up".yellow()
        );
    } else {
        println!("{}", "  ✓ Portainer is listening on port 9000".green());
    }

    Ok(())
}
