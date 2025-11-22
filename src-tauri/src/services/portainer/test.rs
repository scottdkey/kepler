use crate::config::Config;
use crate::services::portainer::api::PortainerApiClient;
use crate::services::portainer::utils;
use anyhow::{Context, Result};
use colored::*;

/// Test Portainer API operations: connectivity, endpoints, stacks
pub async fn test_api_operations(config: &Config) -> Result<()> {
    println!("{}", "=== Portainer API Test ===".cyan());
    println!();

    // Ensure environment variables are loaded from 1Password
    crate::config::load_env_vars()
        .context("Failed to load environment variables from 1Password")?;

    // Get Portainer URL
    let portainer_url = utils::get_portainer_url(config)?;
    println!("{}", format!("Portainer URL: {}", portainer_url).cyan());
    println!();

    // Get API key or credentials
    let api_key = std::env::var("PORTAINER_API_KEY")
        .ok()
        .or_else(|| crate::config::get_1password_field("PORTAINER_API_KEY"))
        .ok_or_else(|| {
            anyhow::anyhow!(
                "PORTAINER_API_KEY must be set. Run 'kepler setup portainer' to configure."
            )
        })?;

    let username = std::env::var("PORTAINER_USER")
        .ok()
        .or_else(|| crate::config::get_1password_field("PORTAINER_USER"));
    let password = std::env::var("PORTAINER_PASSWORD")
        .ok()
        .or_else(|| crate::config::get_1password_field("PORTAINER_PASSWORD"));

    // Create API client
    println!("{}", "1. Testing API authentication...".yellow());
    let client = PortainerApiClient::new_with_credentials(
        &portainer_url,
        &api_key,
        username.as_deref(),
        password.as_deref(),
    )
    .await
    .context("Failed to create Portainer API client")?;
    println!("{}", "  ✓ Authentication successful".green());
    println!();

    // List endpoints
    println!("{}", "2. Listing endpoints...".yellow());
    let endpoints = client
        .list_endpoints()
        .await
        .context("Failed to list endpoints")?;
    println!(
        "{}",
        format!("  ✓ Found {} endpoint(s)", endpoints.len()).green()
    );
    for endpoint in &endpoints {
        println!(
            "    - {} (ID: {}, Type: {}, URL: {})",
            endpoint.name,
            endpoint.id,
            if endpoint.type_field == 1 {
                "Docker"
            } else if endpoint.type_field == 2 {
                "Agent"
            } else {
                "Unknown"
            },
            endpoint.url
        );
    }
    println!();

    if endpoints.is_empty() {
        println!(
            "{}",
            "  ⚠ No endpoints found. You may need to add an endpoint in Portainer UI.".yellow()
        );
        return Ok(());
    }

    // Test with first endpoint (or all if there's only one)
    let test_endpoints = if endpoints.len() == 1 {
        vec![endpoints[0].clone()]
    } else {
        endpoints.clone()
    };

    for endpoint in &test_endpoints {
        println!(
            "{}",
            format!(
                "3. Testing stacks on endpoint: {} (ID: {})...",
                endpoint.name, endpoint.id
            )
            .yellow()
        );

        // List stacks
        match client.list_stacks(endpoint.id).await {
            Ok(stacks) => {
                println!("{}", format!("  ✓ Found {} stack(s)", stacks.len()).green());
                for stack in &stacks {
                    println!("    - {} (ID: {})", stack.name, stack.id);

                    // Show stack file content preview (first 200 chars)
                    let content_preview = if stack.stack_file_content.len() > 200 {
                        format!("{}...", &stack.stack_file_content[..200])
                    } else {
                        stack.stack_file_content.clone()
                    };
                    println!(
                        "      Content preview: {}",
                        content_preview.replace('\n', " ")
                    );
                }
                println!();

                // Test reading a specific stack if any exist
                if let Some(stack) = stacks.first() {
                    println!(
                        "{}",
                        format!(
                            "4. Testing stack read for: {} (ID: {})...",
                            stack.name, stack.id
                        )
                        .yellow()
                    );
                    match client.get_stack(stack.id, endpoint.id).await {
                        Ok(read_stack) => {
                            println!("{}", "  ✓ Successfully read stack".green());
                            println!("    Name: {}", read_stack.name);
                            println!("    ID: {}", read_stack.id);
                            println!(
                                "    Content length: {} bytes",
                                read_stack.stack_file_content.len()
                            );
                        }
                        Err(e) => {
                            println!("{}", format!("  ⚠ Failed to read stack: {}", e).yellow());
                        }
                    }
                    println!();
                }
            }
            Err(e) => {
                println!("{}", format!("  ⚠ Failed to list stacks: {}", e).yellow());
                println!();
            }
        }

        // Test deploying a simple test stack
        println!("{}", "5. Testing stack deployment...".yellow());
        let test_compose = r#"version: '3.8'
services:
  test:
    image: alpine:latest
    command: sleep 3600
    labels:
      - "com.docker.compose.project=kepler-test"
"#;
        let test_stack_name = format!("kepler-test-{}", std::process::id());

        match client
            .deploy_stack(endpoint.id, &test_stack_name, test_compose)
            .await
        {
            Ok(stack_id) => {
                println!(
                    "{}",
                    format!("  ✓ Successfully deployed test stack (ID: {})", stack_id).green()
                );

                // Verify we can read it back
                match client.get_stack(stack_id, endpoint.id).await {
                    Ok(deployed_stack) => {
                        println!("{}", "  ✓ Successfully read deployed stack".green());
                        println!("    Name: {}", deployed_stack.name);
                        println!("    ID: {}", deployed_stack.id);
                    }
                    Err(e) => {
                        println!(
                            "{}",
                            format!("  ⚠ Failed to read deployed stack: {}", e).yellow()
                        );
                    }
                }

                // Clean up: delete the test stack
                println!("{}", "  Cleaning up test stack...".cyan());
                match client.delete_stack(stack_id, endpoint.id).await {
                    Ok(_) => {
                        println!("{}", "  ✓ Test stack deleted".green());
                    }
                    Err(e) => {
                        println!(
                            "{}",
                            format!("  ⚠ Failed to delete test stack: {}", e).yellow()
                        );
                        println!(
                            "    You may need to manually delete stack '{}' from Portainer UI",
                            test_stack_name
                        );
                    }
                }
            }
            Err(e) => {
                println!(
                    "{}",
                    format!("  ⚠ Failed to deploy test stack: {}", e).yellow()
                );
                println!("    This may be expected if Portainer CE has limited API support");
            }
        }
        println!();
    }

    println!("{}", "=== Portainer API Test Complete ===".green());
    Ok(())
}
