use anyhow::Result;
use colored::*;
use std::io::{self, Write};
use crate::utils::SshClient;

/// Docker Compose command type
#[derive(Debug, Clone)]
pub enum DockerComposeCommand {
    Plugin,      // docker compose
    Standalone,  // docker-compose
}

/// Docker management utilities (used by ContainerManager for non-Unraid servers)
pub struct DockerManager {
    ssh: SshClient,
}

impl DockerManager {
    pub fn new(ssh: SshClient) -> Self {
        Self { ssh }
    }

    pub async fn ensure_docker_compose(&self) -> Result<DockerComposeCommand> {
        // Check if docker compose plugin is available
        // First check if docker itself is available
        let docker_check = "command -v docker >/dev/null 2>&1 && echo 'yes' || echo 'no'";
        let output = self.ssh.execute(docker_check)?;
        let stdout = String::from_utf8_lossy(&output.stdout);
        if stdout.trim() != "yes" {
            anyhow::bail!("Docker is not installed on {}. Please install Docker first.", self.ssh.target());
        }

        // Test docker compose plugin by actually running it and checking output
        let check_plugin = "docker compose version 2>&1";
        let output = self.ssh.execute(check_plugin)?;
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
            return Ok(DockerComposeCommand::Plugin);
        }

        // Check if docker-compose standalone is available
        let check_standalone = "command -v docker-compose >/dev/null 2>&1 && docker-compose version >/dev/null 2>&1 && echo 'standalone' || echo 'none'";
        let output = self.ssh.execute(check_standalone)?;
        let stdout = String::from_utf8_lossy(&output.stdout);
        
        if stdout.trim() == "standalone" {
            return Ok(DockerComposeCommand::Standalone);
        }

        // Docker compose not found - prompt user to install
        println!();
        println!("{}", "⚠ Docker Compose is not installed on the remote server".yellow());
        println!("{}", format!("  Server: {}", self.ssh.target()).yellow());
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
                self.ssh.target()
            );
        }
        
        println!();
        println!("{}", "Installing Docker Compose...".yellow());
        self.install_docker_compose().await?;
        
        // Verify installation
        println!("{}", "Verifying installation...".yellow());
        let verify_plugin = "docker compose version 2>&1";
        let output = self.ssh.execute(verify_plugin)?;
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
            println!("{}", "✓ Docker Compose plugin installed successfully".green());
            return Ok(DockerComposeCommand::Plugin);
        }
        
        // Try standalone
        let verify_standalone = "command -v docker-compose >/dev/null 2>&1 && docker-compose version >/dev/null 2>&1 && echo 'standalone' || echo 'none'";
        let output = self.ssh.execute(verify_standalone)?;
        let stdout = String::from_utf8_lossy(&output.stdout);
        
        if stdout.trim() == "standalone" {
            println!("{}", "✓ Docker Compose standalone installed successfully".green());
            return Ok(DockerComposeCommand::Standalone);
        }
        
        anyhow::bail!(
            "Failed to install docker compose. Installation completed but verification failed.\n\
            Please install manually on {}:\n\
            - Debian/Ubuntu: apt-get update && apt-get install -y docker-compose-plugin\n\
            - RHEL/CentOS: yum install -y docker-compose-plugin\n\
            - Or download from: https://github.com/docker/compose/releases",
            self.ssh.target()
        );
    }

    async fn install_docker_compose(&self) -> Result<()> {
        let install_script = r#"
            if command -v apt-get >/dev/null 2>&1; then
                apt-get update -qq && apt-get install -y docker-compose-plugin || {
                    curl -L "https://github.com/docker/compose/releases/latest/download/docker-compose-$(uname -s)-$(uname -m)" -o /usr/local/bin/docker-compose
                    chmod +x /usr/local/bin/docker-compose
                }
            elif command -v yum >/dev/null 2>&1; then
                yum install -y docker-compose-plugin || {
                    curl -L "https://github.com/docker/compose/releases/latest/download/docker-compose-$(uname -s)-$(uname -m)" -o /usr/local/bin/docker-compose
                    chmod +x /usr/local/bin/docker-compose
                }
            elif command -v apk >/dev/null 2>&1; then
                apk add --no-cache docker-compose || {
                    curl -L "https://github.com/docker/compose/releases/latest/download/docker-compose-$(uname -s)-$(uname -m)" -o /usr/local/bin/docker-compose
                    chmod +x /usr/local/bin/docker-compose
                }
            else
                curl -L "https://github.com/docker/compose/releases/latest/download/docker-compose-$(uname -s)-$(uname -m)" -o /usr/local/bin/docker-compose
                chmod +x /usr/local/bin/docker-compose
            fi
        "#;

        self.ssh.execute_success(install_script)?;
        Ok(())
    }


    pub async fn compose_down(&self, compose_cmd: &DockerComposeCommand, file: &str) -> Result<()> {
        let cmd = match compose_cmd {
            DockerComposeCommand::Plugin => {
                format!("cd /tmp && docker compose -f {} down || true", file)
            }
            DockerComposeCommand::Standalone => {
                format!("cd /tmp && docker-compose -f {} down || true", file)
            }
        };
        let _ = self.ssh.execute(&cmd); // Ignore errors (|| true)
        Ok(())
    }

    pub async fn compose_up(&self, compose_cmd: &DockerComposeCommand, file: &str, env_file: Option<&str>) -> Result<()> {
        // Before running compose up, check if the compose file references traefik_network
        println!("{}", format!("  Checking compose file for traefik_network: {}", file).yellow());
        let check_compose_cmd = format!("grep traefik_network {} 2>&1 || true", file);
        let compose_check = self.ssh.execute(&check_compose_cmd)?;
        let compose_stdout = String::from_utf8_lossy(&compose_check.stdout);
        let compose_stderr = String::from_utf8_lossy(&compose_check.stderr);
        let compose_content = format!("{} {}", compose_stdout, compose_stderr);
        
        if compose_content.contains("traefik_network") {
            println!("{}", "  Found traefik_network in compose file, ensuring it exists...".yellow());
            println!("{}", "  Ensuring traefik_network exists before compose up...".yellow());
            
            // Remove and recreate the network to ensure it's fresh
            println!("{}", "  Removing traefik_network if it exists (will recreate)...".yellow());
            let remove_cmd = "docker network rm traefik_network 2>&1 || true";
            let _ = self.ssh.execute(remove_cmd);
            tokio::time::sleep(tokio::time::Duration::from_millis(500)).await;
            
            // Force create the network fresh
            println!("{}", "  Creating traefik_network...".yellow());
            self.create_network("traefik_network").await?;
            
            // Wait for Docker to fully register the network
            tokio::time::sleep(tokio::time::Duration::from_millis(2000)).await;
            
            // Verify it's actually accessible
            let inspect_check = "docker network inspect traefik_network 2>&1";
            let inspect_output = self.ssh.execute(inspect_check)?;
            
            if !inspect_output.status.success() {
                let stderr = String::from_utf8_lossy(&inspect_output.stderr);
                let stdout = String::from_utf8_lossy(&inspect_output.stdout);
                
                let list_cmd = "docker network ls";
                let list_output = self.ssh.execute(list_cmd)?;
                eprintln!("{}", "  Network inspection failed. Available networks:".red());
                eprintln!("{}", String::from_utf8_lossy(&list_output.stdout));
                eprintln!("{}", format!("  stderr: {}", stderr).red());
                eprintln!("{}", format!("  stdout: {}", stdout).red());
                
                anyhow::bail!("Network traefik_network was created but is not accessible. Docker may need to be restarted on the remote server.");
            }
            
            println!("{}", "  traefik_network verified and ready for compose".green());
            
            // Test that docker compose can actually see the network
            let compose_config_cmd = match compose_cmd {
                DockerComposeCommand::Plugin => {
                    format!("cd /tmp && docker compose -f {} config 2>&1", file)
                }
                DockerComposeCommand::Standalone => {
                    format!("cd /tmp && docker-compose -f {} config 2>&1", file)
                }
            };
            
            println!("{}", "  Testing docker compose can resolve external network...".yellow());
            let config_test = self.ssh.execute(&compose_config_cmd)?;
            if !config_test.status.success() {
                let stderr = String::from_utf8_lossy(&config_test.stderr);
                let stdout = String::from_utf8_lossy(&config_test.stdout);
                
                eprintln!("{}", "  Docker compose config check FAILED:".red());
                eprintln!("{}", format!("  stderr: {}", stderr).red());
                eprintln!("{}", format!("  stdout: {}", stdout).red());
                
                if stderr.contains("traefik_network") || stdout.contains("traefik_network") || 
                   stderr.contains("external") || stdout.contains("external") {
                    
                    let list_cmd = "docker network ls";
                    let list_output = self.ssh.execute(list_cmd)?;
                    eprintln!("{}", "  Current networks on system:".yellow());
                    eprintln!("{}", String::from_utf8_lossy(&list_output.stdout));
                    
                    println!("{}", "  Attempting to remove and recreate network...".yellow());
                    let remove_retry = "docker network rm traefik_network 2>&1 || true";
                    let _ = self.ssh.execute(remove_retry);
                    tokio::time::sleep(tokio::time::Duration::from_millis(1000)).await;
                    
                    self.create_network("traefik_network").await?;
                    tokio::time::sleep(tokio::time::Duration::from_millis(2000)).await;
                    
                    let retry_config = self.ssh.execute(&compose_config_cmd)?;
                    if !retry_config.status.success() {
                        let retry_stderr = String::from_utf8_lossy(&retry_config.stderr);
                        let retry_stdout = String::from_utf8_lossy(&retry_config.stdout);
                        eprintln!("{}", "  Retry also failed:".red());
                        eprintln!("{}", format!("  stderr: {}", retry_stderr).red());
                        eprintln!("{}", format!("  stdout: {}", retry_stdout).red());
                        anyhow::bail!("Docker compose cannot resolve external network 'traefik_network' even after recreation. This may indicate a Docker daemon or compose version issue. Try restarting Docker on the remote server.");
                    }
                    println!("{}", "  Network recreated and compose config check passed".green());
                } else {
                    anyhow::bail!("Docker compose config validation failed: {}. This may indicate an issue with the compose file.", stderr);
                }
            } else {
                println!("{}", "  ✓ Docker compose config check passed - network is resolvable".green());
            }
        }
        
        let cmd = match compose_cmd {
            DockerComposeCommand::Plugin => {
                if let Some(env) = env_file {
                    format!("cd /tmp && docker compose -f {} --env-file {} up -d", file, env)
                } else {
                    format!("cd /tmp && docker compose -f {} up -d", file)
                }
            }
            DockerComposeCommand::Standalone => {
                if let Some(env) = env_file {
                    format!("cd /tmp && docker-compose -f {} --env-file {} up -d", file, env)
                } else {
                    format!("cd /tmp && docker-compose -f {} up -d", file)
                }
            }
        };
        self.ssh.execute_success(&cmd)?;
        Ok(())
    }

    pub async fn create_network(&self, name: &str) -> Result<()> {
        // Check if network already exists
        let check_cmd = format!("docker network inspect {} 2>&1", name);
        let check_output = self.ssh.execute(&check_cmd)?;
        
        if check_output.status.success() {
            println!("{}", format!("  Network '{}' already exists", name).green());
            return Ok(());
        }
        
        // Network doesn't exist, create it with bridge driver
        println!("{}", format!("  Creating network '{}'...", name).yellow());
        let cmd = format!("docker network create --driver bridge {}", name);
        let output = self.ssh.execute(&cmd)?;
        
        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            let stdout = String::from_utf8_lossy(&output.stdout);
            
            if stderr.contains("already exists") || stdout.contains("already exists") {
                println!("{}", format!("  Network '{}' already exists", name).green());
                return Ok(());
            }
            
            eprintln!("{}", format!("  Error creating network: {}", stderr).red());
            eprintln!("{}", format!("  stdout: {}", stdout).yellow());
            anyhow::bail!("Failed to create network {}: {}", name, stderr);
        }
        
        // Verify the network was actually created
        tokio::time::sleep(tokio::time::Duration::from_millis(1000)).await;
        
        let verify_cmd = format!("docker network inspect {} 2>&1", name);
        let verify_output = self.ssh.execute(&verify_cmd)?;
        
        if !verify_output.status.success() {
            let verify_stderr = String::from_utf8_lossy(&verify_output.stderr);
            let verify_stdout = String::from_utf8_lossy(&verify_output.stdout);
            eprintln!("{}", format!("  Network creation reported success but verification failed").red());
            eprintln!("{}", format!("  stderr: {}", verify_stderr).yellow());
            eprintln!("{}", format!("  stdout: {}", verify_stdout).yellow());
            
            let list_cmd = "docker network ls";
            let list_output = self.ssh.execute(list_cmd)?;
            eprintln!("{}", "  Available networks:".yellow());
            eprintln!("{}", String::from_utf8_lossy(&list_output.stdout));
            
            anyhow::bail!(
                "Network '{}' creation reported success but network not found. Docker may need to be restarted.",
                name
            );
        }
        
        tokio::time::sleep(tokio::time::Duration::from_millis(500)).await;
        let final_check = format!("docker network inspect {} --format '{{{{.Name}}}}' 2>&1", name);
        let final_output = self.ssh.execute(&final_check)?;
        
        if !final_output.status.success() {
            anyhow::bail!(
                "Network '{}' exists but docker compose cannot access it. This may be a Docker daemon issue.",
                name
            );
        }
        
        let network_name = String::from_utf8_lossy(&final_output.stdout).trim().to_string();
        if network_name != name {
            anyhow::bail!(
                "Network name mismatch: expected '{}', got '{}'",
                name,
                network_name
            );
        }
        
        println!("{}", format!("  Network '{}' created and verified", name).green());
        Ok(())
    }

    pub async fn remove_network(&self, name: &str) -> Result<()> {
        let check_cmd = format!("docker network inspect {} >/dev/null 2>&1", name);
        let check_output = self.ssh.execute(&check_cmd)?;
        
        if !check_output.status.success() {
            println!("{}", format!("  Network '{}' does not exist, skipping", name).yellow());
            return Ok(());
        }
        
        let cmd = format!("docker network rm {}", name);
        let output = self.ssh.execute(&cmd)?;
        
        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            if stderr.contains("has active endpoints") || stderr.contains("is in use") {
                println!("{}", format!("  Warning: Network '{}' is in use, skipping removal", name).yellow());
                println!("{}", "  Stop containers using this network first, then remove manually".yellow());
                return Ok(());
            }
            anyhow::bail!("Failed to remove network {}: {}", name, stderr);
        }
        
        println!("{}", format!("  Network '{}' removed successfully", name).green());
        Ok(())
    }

    pub async fn check_docker(&self) -> Result<bool> {
        let output = self.ssh.execute("command -v docker >/dev/null 2>&1")?;
        Ok(output.status.success())
    }
}

