use super::types::DockerComposeCommand;
use crate::utils::SshClient;
use anyhow::Result;
use colored::*;
use std::io::{self, Write};

pub async fn ensure_docker_compose(ssh: &SshClient) -> Result<DockerComposeCommand> {
    // Check if docker compose plugin is available
    // First check if docker itself is available
    let docker_check = "command -v docker >/dev/null 2>&1 && echo 'yes' || echo 'no'";
    let output = ssh.execute(docker_check)?;
    let stdout = String::from_utf8_lossy(&output.stdout);
    if stdout.trim() != "yes" {
        anyhow::bail!(
            "Docker is not installed on {}. Please install Docker first.",
            ssh.target()
        );
    }

    // Test docker compose plugin by actually running it and checking output
    // First check if the plugin file exists
    let check_plugin_file = "test -f /usr/local/lib/docker/cli-plugins/docker-compose && echo 'exists' || echo 'missing'";
    let file_check = ssh.execute(check_plugin_file)?;
    let file_exists = String::from_utf8_lossy(&file_check.stdout).trim() == "exists";

    if file_exists {
        // Plugin file exists, try to use it
        let check_plugin = "docker compose version 2>&1";
        let output = ssh.execute(check_plugin)?;
        let stderr = String::from_utf8_lossy(&output.stderr);
        let stdout = String::from_utf8_lossy(&output.stdout);
        let combined = format!("{} {}", stderr, stdout).to_lowercase();

        // Check for explicit "unknown command" errors
        let has_unknown_command = combined.contains("unknown command")
            || combined.contains("command not found")
            || (stderr.contains("unknown command") && !stdout.contains("version"));

        // If plugin file exists and command doesn't show "unknown command", it's likely working
        // Even if it shows help, the plugin exists and can be used
        if !has_unknown_command
            && (output.status.success()
                || stdout.contains("version")
                || stdout.contains("compose")
                || stdout.contains("Docker Compose"))
        {
            println!("{}", "  ✓ Docker Compose plugin detected".green());
            return Ok(DockerComposeCommand::Plugin);
        }
    }

    // If file doesn't exist or command failed, try running the command anyway
    let check_plugin = "docker compose version 2>&1";
    let output = ssh.execute(check_plugin)?;
    let stderr = String::from_utf8_lossy(&output.stderr);
    let stdout = String::from_utf8_lossy(&output.stdout);
    let combined = format!("{} {}", stderr, stdout).to_lowercase();

    let has_error = combined.contains("unknown command")
        || combined.contains("command not found")
        || (stderr.contains("unknown command") && !stdout.contains("version"));

    let has_version_info = (stdout.contains("version")
        || stdout.contains("compose")
        || stdout.contains("Docker Compose"))
        && !has_error;

    if output.status.success() && !has_error && has_version_info {
        println!("{}", "  ✓ Docker Compose plugin detected".green());
        return Ok(DockerComposeCommand::Plugin);
    }

    // Plugin not available - try to install it automatically
    println!(
        "{}",
        "  Docker Compose plugin not found, installing...".yellow()
    );
    if let Err(e) = install_docker_compose(ssh).await {
        println!(
            "{}",
            format!("  ⚠ Failed to install plugin: {}", e).yellow()
        );
        println!(
            "{}",
            "  Falling back to standalone docker-compose...".yellow()
        );
    } else {
        // Verify installation - wait a moment for Docker to recognize the plugin
        tokio::time::sleep(tokio::time::Duration::from_millis(1000)).await;

        let verify_plugin = "docker compose version 2>&1";
        let verify_output = ssh.execute(verify_plugin)?;
        let verify_stderr = String::from_utf8_lossy(&verify_output.stderr);
        let verify_stdout = String::from_utf8_lossy(&verify_output.stdout);
        let verify_combined = format!("{} {}", verify_stderr, verify_stdout).to_lowercase();

        // Check if it's showing the help/usage (which means plugin exists but wrong command format)
        // vs "unknown command" (which means plugin doesn't exist)
        let is_unknown_command = verify_combined.contains("unknown command")
            || verify_combined.contains("command not found")
            || (verify_stderr.contains("unknown command") && !verify_stdout.contains("version"));

        let is_help_output = verify_combined.contains("usage:")
            || verify_combined.contains("see 'docker --help'")
            || verify_stdout.contains("Management Commands:")
            || verify_stdout.contains("Commands:");

        // If it shows help/usage, the plugin exists but we need to use it correctly
        // If it shows version info, the plugin works
        let has_version_info = verify_stdout.contains("version")
            || verify_stdout.contains("Docker Compose version")
            || verify_stdout.contains("compose version");

        if !is_unknown_command
            && (has_version_info || (verify_output.status.success() && !is_help_output))
        {
            println!(
                "{}",
                "  ✓ Docker Compose plugin installed successfully".green()
            );
            return Ok(DockerComposeCommand::Plugin);
        } else if is_help_output && !is_unknown_command {
            // Plugin exists but showing help - this might mean we need to check differently
            // Try running with --version flag
            let version_check = "docker compose --version 2>&1";
            let version_output = ssh.execute(version_check)?;
            let version_stdout = String::from_utf8_lossy(&version_output.stdout);
            if version_stdout.contains("version") || version_output.status.success() {
                println!(
                    "{}",
                    "  ✓ Docker Compose plugin installed successfully".green()
                );
                return Ok(DockerComposeCommand::Plugin);
            }
        }

        println!(
            "{}",
            format!(
                "  ⚠ Plugin installation verification failed. stdout: {}, stderr: {}",
                verify_stdout.trim(),
                verify_stderr.trim()
            )
            .yellow()
        );
    }

    // Check if docker-compose standalone is available
    let check_standalone = "command -v docker-compose >/dev/null 2>&1 && docker-compose version >/dev/null 2>&1 && echo 'standalone' || echo 'none'";
    let output = ssh.execute(check_standalone)?;
    let stdout = String::from_utf8_lossy(&output.stdout);

    if stdout.trim() == "standalone" {
        return Ok(DockerComposeCommand::Standalone);
    }

    // Docker compose not found - prompt user to install
    println!();
    println!(
        "{}",
        "⚠ Docker Compose is not installed on the remote server".yellow()
    );
    println!("{}", format!("  Server: {}", ssh.target()).yellow());
    println!();
    println!("{}", "Docker Compose is required for deployment.".yellow());
    println!("{}", "Would you like to install it automatically?".yellow());
    print!("  Install Docker Compose? [Y/n]: ");
    io::stdout().flush()?;

    let mut input = String::new();
    io::stdin().read_line(&mut input)?;

    if input.trim().to_lowercase() == "n" || input.trim().to_lowercase() == "no" {
        anyhow::bail!(
            "Docker Compose installation cancelled. Please install it manually on {}:\n\
            - Debian/Ubuntu: apt-get install docker-compose-plugin\n\
            - RHEL/CentOS: yum install docker-compose-plugin\n\
            - Or download from: https://github.com/docker/compose/releases",
            ssh.target()
        );
    }

    println!();
    println!("{}", "Installing Docker Compose...".yellow());
    install_docker_compose(ssh).await?;

    // Verify installation
    println!("{}", "Verifying installation...".yellow());
    let verify_plugin = "docker compose version 2>&1";
    let output = ssh.execute(verify_plugin)?;
    let stderr = String::from_utf8_lossy(&output.stderr);
    let stdout = String::from_utf8_lossy(&output.stdout);
    let combined = format!("{} {}", stderr, stdout).to_lowercase();

    let has_error = combined.contains("unknown command")
        || combined.contains("command not found")
        || combined.contains("unknown shorthand flag")
        || combined.contains("see 'docker --help'")
        || combined.contains("usage:")
        || stderr.contains("unknown shorthand flag")
        || (!output.status.success());

    let has_version_info = (stdout.contains("version") || stdout.contains("compose"))
        && !combined.contains("usage:")
        && !combined.contains("see 'docker --help'");

    if output.status.success() && !has_error && has_version_info {
        println!(
            "{}",
            "✓ Docker Compose plugin installed successfully".green()
        );
        return Ok(DockerComposeCommand::Plugin);
    }

    // Try standalone
    let verify_standalone = "command -v docker-compose >/dev/null 2>&1 && docker-compose version >/dev/null 2>&1 && echo 'standalone' || echo 'none'";
    let output = ssh.execute(verify_standalone)?;
    let stdout = String::from_utf8_lossy(&output.stdout);

    if stdout.trim() == "standalone" {
        println!(
            "{}",
            "✓ Docker Compose standalone installed successfully".green()
        );
        return Ok(DockerComposeCommand::Standalone);
    }

    anyhow::bail!(
        "Failed to install docker compose. Installation completed but verification failed.\n\
        Please install manually on {}:\n\
        - Debian/Ubuntu: apt-get update && apt-get install -y docker-compose-plugin\n\
        - RHEL/CentOS: yum install -y docker-compose-plugin\n\
        - Or download from: https://github.com/docker/compose/releases",
        ssh.target()
    );
}

async fn install_docker_compose(ssh: &SshClient) -> Result<()> {
    // Install Docker Compose plugin (docker compose, not docker-compose)
    // Install from official Docker Compose repository, not Unraid-specific versions
    // The plugin is installed as a Docker CLI plugin in the standard location
    let install_script = r#"
        set -e
        
        # Verify Docker is installed and get version
        if ! command -v docker >/dev/null 2>&1; then
            echo "Error: Docker is not installed"
            exit 1
        fi
        
        DOCKER_VERSION=$(docker --version)
        echo "Detected Docker: $DOCKER_VERSION"
        
        # Determine architecture
        ARCH=$(uname -m)
        case "$ARCH" in
            x86_64) DOCKER_ARCH="x86_64" ;;
            aarch64|arm64) DOCKER_ARCH="aarch64" ;;
            armv7l|armhf) DOCKER_ARCH="armv7" ;;
            *) DOCKER_ARCH="x86_64" ;;
        esac
        
        # Determine OS
        OS=$(uname -s | tr '[:upper:]' '[:lower:]')
        
        # Use standard Docker CLI plugin directory (not Unraid-specific)
        PLUGIN_DIR="/usr/local/lib/docker/cli-plugins"
        mkdir -p "$PLUGIN_DIR"
        
        # Remove any existing Unraid-specific or old Docker Compose installations
        # Check for Unraid-specific locations and remove them
        if [ -f "/usr/local/emhttp/plugins/dynamix.docker.manager/docker-compose" ]; then
            echo "Removing Unraid-specific Docker Compose installation"
            rm -f "/usr/local/emhttp/plugins/dynamix.docker.manager/docker-compose"
        fi
        
        # Remove any existing plugin in standard location
        if [ -f "$PLUGIN_DIR/docker-compose" ]; then
            echo "Removing existing Docker Compose plugin"
            rm -f "$PLUGIN_DIR/docker-compose"
        fi
        
        # Download and install Docker Compose plugin from official repository
        # Use official docker/compose releases (not Unraid-specific)
        echo "Downloading Docker Compose from official repository..."
        COMPOSE_VERSION=$(curl -s https://api.github.com/repos/docker/compose/releases/latest | grep '"tag_name":' | sed -E 's/.*"([^"]+)".*/\1/')
        if [ -z "$COMPOSE_VERSION" ]; then
            echo "Warning: Could not determine latest version, using v2.24.0"
            COMPOSE_VERSION="v2.24.0"
        fi
        
        echo "Installing Docker Compose ${COMPOSE_VERSION} for ${OS}-${DOCKER_ARCH}"
        PLUGIN_URL="https://github.com/docker/compose/releases/download/${COMPOSE_VERSION}/docker-compose-${OS}-${DOCKER_ARCH}"
        
        # Download with error handling
        if ! curl -L -f "$PLUGIN_URL" -o "$PLUGIN_DIR/docker-compose"; then
            echo "Error: Failed to download Docker Compose from official repository"
            exit 1
        fi
        
        chmod +x "$PLUGIN_DIR/docker-compose"
        
        # Verify installation by checking the binary
        if [ ! -f "$PLUGIN_DIR/docker-compose" ] || [ ! -x "$PLUGIN_DIR/docker-compose" ]; then
            echo "Error: Docker Compose plugin was not installed correctly"
            exit 1
        fi
        
        # Verify it works with the installed Docker version
        if ! docker compose version >/dev/null 2>&1; then
            echo "Error: Docker Compose installation completed but verification failed"
            echo "Docker version: $DOCKER_VERSION"
            echo "Compose plugin location: $PLUGIN_DIR/docker-compose"
            exit 1
        fi
        
        echo "Docker Compose ${COMPOSE_VERSION} installed successfully"
    "#;

    ssh.execute_success(install_script)?;
    Ok(())
}

pub async fn compose_down(
    ssh: &SshClient,
    compose_cmd: &DockerComposeCommand,
    file: &str,
) -> Result<()> {
    // Extract directory from file path for cd command
    let file_dir = std::path::Path::new(file)
        .parent()
        .and_then(|p| p.to_str())
        .unwrap_or("/");
    let cmd = match compose_cmd {
        DockerComposeCommand::Plugin => {
            format!(
                "cd {} && docker compose -f {} down 2>&1 || true",
                file_dir, file
            )
        }
        DockerComposeCommand::Standalone => {
            format!(
                "cd {} && docker-compose -f {} down 2>&1 || true",
                file_dir, file
            )
        }
    };
    // Execute and show output for debugging, but don't fail on errors (|| true means it won't fail)
    let output = ssh.execute(&cmd)?;
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);

    // Only show output if there's something interesting (not just "no containers" messages)
    if !stdout.trim().is_empty() && !stdout.contains("No resources found") {
        println!(
            "{}",
            format!("  Compose down output: {}", stdout.trim()).cyan()
        );
    }
    if !stderr.trim().is_empty() && !stderr.contains("No resources found") {
        eprintln!(
            "{}",
            format!("  Compose down stderr: {}", stderr.trim()).yellow()
        );
    }
    Ok(())
}

pub async fn compose_up(
    ssh: &SshClient,
    compose_cmd: &DockerComposeCommand,
    file: &str,
    env_file: Option<&str>,
) -> Result<()> {
    use super::network::create_network;

    // Before running compose up, check if the compose file references br0 or traefik_network
    println!(
        "{}",
        format!("  Checking compose file for br0 network: {}", file).yellow()
    );
    let check_compose_cmd = format!("grep -E 'br0|traefik_network' {} 2>&1 || true", file);
    let compose_check = ssh.execute(&check_compose_cmd)?;
    let compose_stdout = String::from_utf8_lossy(&compose_check.stdout);
    let compose_stderr = String::from_utf8_lossy(&compose_check.stderr);
    let compose_content = format!("{} {}", compose_stdout, compose_stderr);

    if compose_content.contains("br0") {
        println!(
            "{}",
            "  Found br0 in compose file, verifying it exists...".yellow()
        );

        // Verify br0 network exists (it should already exist on Unraid)
        let inspect_check = "docker network inspect br0 2>&1";
        let inspect_output = ssh.execute(inspect_check)?;

        if !inspect_output.status.success() {
            println!("{}", "  ⚠ br0 network not found - it should exist on Unraid. Please create it manually if needed.".yellow());
        } else {
            println!(
                "{}",
                "  ✓ br0 network verified and ready for compose".green()
            );
        }
    } else if compose_content.contains("traefik_network") {
        // Legacy support for traefik_network
        println!(
            "{}",
            "  Found traefik_network in compose file (legacy), ensuring it exists...".yellow()
        );
        println!(
            "{}",
            "  Ensuring traefik_network exists before compose up...".yellow()
        );

        // Remove and recreate the network to ensure it's fresh
        println!(
            "{}",
            "  Removing traefik_network if it exists (will recreate)...".yellow()
        );
        let remove_cmd = "docker network rm traefik_network 2>&1 || true";
        let _ = ssh.execute(remove_cmd);
        tokio::time::sleep(tokio::time::Duration::from_millis(500)).await;

        // Force create the network fresh
        println!("{}", "  Creating traefik_network...".yellow());
        create_network(ssh, "traefik_network").await?;

        // Wait for Docker to fully register the network
        tokio::time::sleep(tokio::time::Duration::from_millis(2000)).await;

        // Verify it's actually accessible
        let inspect_check = "docker network inspect traefik_network 2>&1";
        let inspect_output = ssh.execute(inspect_check)?;

        if !inspect_output.status.success() {
            let stderr = String::from_utf8_lossy(&inspect_output.stderr);
            let stdout = String::from_utf8_lossy(&inspect_output.stdout);

            let list_cmd = "docker network ls";
            let list_output = ssh.execute(list_cmd)?;
            eprintln!(
                "{}",
                "  Network inspection failed. Available networks:".red()
            );
            eprintln!("{}", String::from_utf8_lossy(&list_output.stdout));
            eprintln!("{}", format!("  stderr: {}", stderr).red());
            eprintln!("{}", format!("  stdout: {}", stdout).red());

            anyhow::bail!("Network traefik_network was created but is not accessible. Docker may need to be restarted on the remote server.");
        }

        println!(
            "{}",
            "  traefik_network verified and ready for compose".green()
        );

        // Test that docker compose can actually see the network
        let file_dir = std::path::Path::new(file)
            .parent()
            .and_then(|p| p.to_str())
            .unwrap_or("/");
        let compose_config_cmd = match compose_cmd {
            DockerComposeCommand::Plugin => {
                format!("cd {} && docker compose -f {} config 2>&1", file_dir, file)
            }
            DockerComposeCommand::Standalone => {
                format!("cd {} && docker-compose -f {} config 2>&1", file_dir, file)
            }
        };

        println!(
            "{}",
            "  Testing docker compose can resolve external network...".yellow()
        );
        let config_test = ssh.execute(&compose_config_cmd)?;
        if !config_test.status.success() {
            let stderr = String::from_utf8_lossy(&config_test.stderr);
            let stdout = String::from_utf8_lossy(&config_test.stdout);

            eprintln!("{}", "  Docker compose config check FAILED:".red());
            eprintln!("{}", format!("  stderr: {}", stderr).red());
            eprintln!("{}", format!("  stdout: {}", stdout).red());

            if stderr.contains("traefik_network")
                || stdout.contains("traefik_network")
                || stderr.contains("external")
                || stdout.contains("external")
            {
                let list_cmd = "docker network ls";
                let list_output = ssh.execute(list_cmd)?;
                eprintln!("{}", "  Current networks on system:".yellow());
                eprintln!("{}", String::from_utf8_lossy(&list_output.stdout));

                println!(
                    "{}",
                    "  Attempting to remove and recreate network...".yellow()
                );
                let remove_retry = "docker network rm traefik_network 2>&1 || true";
                let _ = ssh.execute(remove_retry);
                tokio::time::sleep(tokio::time::Duration::from_millis(1000)).await;

                create_network(ssh, "traefik_network").await?;
                tokio::time::sleep(tokio::time::Duration::from_millis(2000)).await;

                let retry_config = ssh.execute(&compose_config_cmd)?;
                if !retry_config.status.success() {
                    let retry_stderr = String::from_utf8_lossy(&retry_config.stderr);
                    let retry_stdout = String::from_utf8_lossy(&retry_config.stdout);
                    eprintln!("{}", "  Retry also failed:".red());
                    eprintln!("{}", format!("  stderr: {}", retry_stderr).red());
                    eprintln!("{}", format!("  stdout: {}", retry_stdout).red());
                    anyhow::bail!("Docker compose cannot resolve external network 'traefik_network' even after recreation. This may indicate a Docker daemon or compose version issue. Try restarting Docker on the remote server.");
                }
                println!(
                    "{}",
                    "  Network recreated and compose config check passed".green()
                );
            } else {
                anyhow::bail!("Docker compose config validation failed: {}. This may indicate an issue with the compose file.", stderr);
            }
        } else {
            println!(
                "{}",
                "  ✓ Docker compose config check passed - network is resolvable".green()
            );
        }
    }

    // Extract directory from file path for cd command
    let file_dir = std::path::Path::new(file)
        .parent()
        .and_then(|p| p.to_str())
        .unwrap_or("/");
    let cmd = match compose_cmd {
        DockerComposeCommand::Plugin => {
            if let Some(env) = env_file {
                format!(
                    "cd {} && docker compose -f {} --env-file {} up -d --remove-orphans --force-recreate",
                    file_dir, file, env
                )
            } else {
                format!(
                    "cd {} && docker compose -f {} up -d --remove-orphans --force-recreate",
                    file_dir, file
                )
            }
        }
        DockerComposeCommand::Standalone => {
            if let Some(env) = env_file {
                format!(
                    "cd {} && docker-compose -f {} --env-file {} up -d --remove-orphans --force-recreate",
                    file_dir, file, env
                )
            } else {
                format!(
                    "cd {} && docker-compose -f {} up -d --remove-orphans --force-recreate",
                    file_dir, file
                )
            }
        }
    };

    println!("{}", format!("  Executing: {}", cmd).cyan());
    // Execute the command and capture detailed error information
    let output = match ssh.execute(&cmd) {
        Ok(output) => output,
        Err(e) => {
            eprintln!("{}", "  ✗ Failed to execute docker compose command".red());
            eprintln!("{}", format!("  Error: {}", e).red());
            return Err(e);
        }
    };

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        let stdout = String::from_utf8_lossy(&output.stdout);
        let exit_code = output.status.code().unwrap_or(-1);

        eprintln!("{}", "  ✗ Docker compose up failed".red());
        eprintln!("{}", format!("  Exit code: {}", exit_code).red());
        if !stdout.trim().is_empty() {
            eprintln!("{}", format!("  stdout:\n{}", stdout).yellow());
        }
        if !stderr.trim().is_empty() {
            eprintln!("{}", format!("  stderr:\n{}", stderr).yellow());
        }

        // Try to get more context by checking docker compose version
        let version_check = match compose_cmd {
            DockerComposeCommand::Plugin => "docker compose version 2>&1",
            DockerComposeCommand::Standalone => "docker-compose version 2>&1",
        };
        if let Ok(version_output) = ssh.execute(version_check) {
            let version_stdout = String::from_utf8_lossy(&version_output.stdout);
            eprintln!(
                "{}",
                format!("  Docker compose version: {}", version_stdout.trim()).cyan()
            );
        }

        anyhow::bail!(
            "Docker compose command failed with exit code {}:\nCommand: {}\nstdout: {}\nstderr: {}",
            exit_code,
            cmd,
            stdout,
            stderr
        );
    }

    println!("{}", "  ✓ Docker compose up completed successfully".green());
    Ok(())
}
