// Docker network management utilities
use crate::utils::SshClient;
use anyhow::Result;
use colored::*;

/// Create a Docker network with bridge driver
pub async fn create_network(ssh: &SshClient, name: &str) -> Result<()> {
    // Check if network already exists
    let check_cmd = format!("docker network inspect {} 2>&1", name);
    let check_output = ssh.execute(&check_cmd)?;

    if check_output.status.success() {
        println!("{}", format!("  Network '{}' already exists", name).green());
        return Ok(());
    }

    // Network doesn't exist, create it with bridge driver
    println!("{}", format!("  Creating network '{}'...", name).yellow());
    let cmd = format!("docker network create --driver bridge {}", name);
    let output = ssh.execute(&cmd)?;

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
    let verify_output = ssh.execute(&verify_cmd)?;

    if !verify_output.status.success() {
        let verify_stderr = String::from_utf8_lossy(&verify_output.stderr);
        let verify_stdout = String::from_utf8_lossy(&verify_output.stdout);
        eprintln!(
            "{}",
            format!("  Network creation reported success but verification failed").red()
        );
        eprintln!("{}", format!("  stderr: {}", verify_stderr).yellow());
        eprintln!("{}", format!("  stdout: {}", verify_stdout).yellow());

        let list_cmd = "docker network ls";
        let list_output = ssh.execute(list_cmd)?;
        eprintln!("{}", "  Available networks:".yellow());
        eprintln!("{}", String::from_utf8_lossy(&list_output.stdout));

        anyhow::bail!(
            "Network '{}' creation reported success but network not found. Docker may need to be restarted.",
            name
        );
    }

    tokio::time::sleep(tokio::time::Duration::from_millis(500)).await;
    let final_check = format!(
        "docker network inspect {} --format '{{{{.Name}}}}' 2>&1",
        name
    );
    let final_output = ssh.execute(&final_check)?;

    if !final_output.status.success() {
        anyhow::bail!(
            "Network '{}' exists but docker compose cannot access it. This may be a Docker daemon issue.",
            name
        );
    }

    let network_name = String::from_utf8_lossy(&final_output.stdout)
        .trim()
        .to_string();
    if network_name != name {
        anyhow::bail!(
            "Network name mismatch: expected '{}', got '{}'",
            name,
            network_name
        );
    }

    println!(
        "{}",
        format!("  Network '{}' created and verified", name).green()
    );
    Ok(())
}

/// Remove a Docker network
pub async fn remove_network(ssh: &SshClient, name: &str) -> Result<()> {
    let check_cmd = format!("docker network inspect {} >/dev/null 2>&1", name);
    let check_output = ssh.execute(&check_cmd)?;

    if !check_output.status.success() {
        println!(
            "{}",
            format!("  Network '{}' does not exist, skipping", name).yellow()
        );
        return Ok(());
    }

    let cmd = format!("docker network rm {}", name);
    let output = ssh.execute(&cmd)?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        if stderr.contains("has active endpoints") || stderr.contains("is in use") {
            println!(
                "{}",
                format!("  Warning: Network '{}' is in use, skipping removal", name).yellow()
            );
            println!(
                "{}",
                "  Stop containers using this network first, then remove manually".yellow()
            );
            return Ok(());
        }
        anyhow::bail!("Failed to remove network {}: {}", name, stderr);
    }

    println!(
        "{}",
        format!("  Network '{}' removed successfully", name).green()
    );
    Ok(())
}

/// Create a macvlan network for a container with a dedicated IP
/// This allows the container to have its own IP on the network, separate from the host
pub async fn create_macvlan_network(
    ssh: &SshClient,
    network_name: &str,
    subnet: &str,
    interface: &str,
) -> Result<()> {
    println!(
        "{}",
        format!("Creating {} with macvlan driver...", network_name).yellow()
    );

    // Remove existing network if it exists (macvlan networks can't be modified)
    let remove_cmd = format!("docker network rm {} 2>/dev/null || true", network_name);
    ssh.execute(&remove_cmd)?;

    // Create macvlan network without gateway (uses parent interface gateway)
    // This avoids conflicts with existing network gateways (like AdGuard)
    let create_cmd = format!(
        "docker network create -d macvlan --subnet={} -o parent={} {} 2>/dev/null || true",
        subnet, interface, network_name
    );
    let network_output = ssh.execute(&create_cmd)?;

    // Check if network was created successfully
    let verify_cmd = format!("docker network inspect {} >/dev/null 2>&1", network_name);
    let verify_output = ssh.execute(&verify_cmd)?;

    if verify_output.status.success() {
        println!(
            "{}",
            format!("  ✓ Network {} created successfully", network_name).green()
        );
        Ok(())
    } else {
        // If creation failed, check if it's because network already exists with different config
        let inspect_cmd = format!(
            "docker network inspect {} --format '{{{{.Driver}}}}' 2>/dev/null || echo ''",
            network_name
        );
        let inspect_output = ssh.execute(&inspect_cmd)?;
        let driver = String::from_utf8_lossy(&inspect_output.stdout)
            .trim()
            .to_string();

        if driver == "macvlan" {
            println!(
                "{}",
                format!(
                    "  ⚠ Network {} already exists with macvlan driver, continuing...",
                    network_name
                )
                .yellow()
            );
            Ok(())
        } else if !driver.is_empty() {
            println!(
                "{}",
                format!(
                    "  ⚠ Network exists with different driver ({}), removing and recreating...",
                    driver
                )
                .yellow()
            );
            ssh.execute(&remove_cmd)?;
            let retry_output = ssh.execute(&create_cmd)?;
            if retry_output.status.success() {
                println!(
                    "{}",
                    format!("  ✓ Network {} recreated successfully", network_name).green()
                );
                Ok(())
            } else {
                let stderr = String::from_utf8_lossy(&retry_output.stderr);
                anyhow::bail!(
                    "Failed to create {}: {}. Check that interface {} exists and subnet {} is available.",
                    network_name, stderr, interface, subnet
                );
            }
        } else {
            let stderr = String::from_utf8_lossy(&network_output.stderr);
            anyhow::bail!(
                "Failed to create {}: {}. Check that interface {} exists and subnet {} is available.",
                network_name, stderr, interface, subnet
            );
        }
    }
}
