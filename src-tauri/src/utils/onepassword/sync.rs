// Sync 1Password with env.example
use super::client::{check_op_cli, get_item_json, get_op_item};
use anyhow::{Context, Result};
use colored::*;
use std::collections::{HashMap, HashSet};
use std::fs;
use std::process::Command;

/// Update 1Password item from env.example
/// Syncs environment variables from env.example and removes old values not in env.example
/// This preserves existing values in 1Password - only adds/updates fields that exist in env.example
pub fn update_from_env_example() -> Result<()> {
    println!("{}", "🔄 Updating 1Password from env.example".cyan());
    println!();

    check_op_cli()?;

    // Find env.example file
    let project_root = crate::config::find_project_root_fallback()?;
    let env_example_path = project_root.join("env.example");

    if !env_example_path.exists() {
        anyhow::bail!("env.example not found at: {:?}", env_example_path);
    }

    println!(
        "{}",
        format!("  Reading env.example from: {:?}", env_example_path).cyan()
    );
    let env_example_content =
        fs::read_to_string(&env_example_path).context("Failed to read env.example file")?;

    // Parse env.example to extract variable names
    let mut expected_vars = HashSet::new();
    for line in env_example_content.lines() {
        let line = line.trim();
        // Skip comments and empty lines
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        // Extract variable name (everything before =)
        if let Some(equal_pos) = line.find('=') {
            let var_name = line[..equal_pos].trim();
            if !var_name.is_empty() {
                expected_vars.insert(var_name.to_string());
            }
        }
    }

    println!(
        "{}",
        format!("  Found {} variables in env.example", expected_vars.len()).cyan()
    );
    println!();

    let op_item = get_op_item();
    println!("{}", format!("  Using 1Password item: {}", op_item).cyan());
    println!();

    let item_json = get_item_json(&op_item)?;

    // Get current fields
    let fields = item_json
        .get("fields")
        .and_then(|f| f.as_array())
        .context("Item JSON doesn't have 'fields' array")?;

    // Track which fields exist in 1Password
    let mut existing_fields = HashMap::new();
    for field in fields.iter() {
        if let Some(label) = field.get("label").and_then(|l| l.as_str()) {
            if let Some(value_obj) = field.get("value") {
                let value = if let Some(value_str) = value_obj.as_str() {
                    value_str.trim().to_string()
                } else if let Some(value_obj) = value_obj.as_object() {
                    value_obj
                        .get("value")
                        .and_then(|v| v.as_str())
                        .map(|s| s.trim().to_string())
                        .unwrap_or_default()
                } else {
                    String::new()
                };
                existing_fields.insert(label.to_string(), value);
            }
        }
    }

    // Find fields to add (in env.example but missing in 1Password)
    let mut fields_to_add = Vec::new();
    for var in &expected_vars {
        if !existing_fields.contains_key(var) {
            fields_to_add.push(var.clone());
        }
    }

    // Add missing fields with placeholder values
    if !fields_to_add.is_empty() {
        println!(
            "{}",
            format!("  Found {} field(s) to add:", fields_to_add.len()).cyan()
        );
        for var in &fields_to_add {
            println!("{}", format!("    - {}", var).cyan());
        }
        println!();

        let mut added_count = 0;
        for var in &fields_to_add {
            // Add new field with placeholder value
            let add_cmd = Command::new("op")
                .arg("item")
                .arg("edit")
                .arg(&op_item)
                .arg(&format!("{}[text]=placeholder", var))
                .output();

            if let Ok(output) = add_cmd {
                if output.status.success() {
                    println!("{}", format!("  ✓ Added: {}", var).green());
                    added_count += 1;
                } else {
                    let stderr = String::from_utf8_lossy(&output.stderr);
                    println!(
                        "{}",
                        format!("  ⚠ Failed to add {}: {}", var, stderr).yellow()
                    );
                }
            } else {
                println!(
                    "{}",
                    format!("  ⚠ Failed to add {}: command failed", var).yellow()
                );
            }
        }

        if added_count > 0 {
            println!();
            println!("{}", format!("  ✓ Added {} field(s)", added_count).green());
        }
        println!();
    }

    // Find fields to remove (exist in 1Password but not in env.example)
    let fields_to_remove: Vec<String> = existing_fields
        .keys()
        .filter(|&key| !expected_vars.contains(key))
        .cloned()
        .collect();

    // Remove fields that are not in env.example
    if !fields_to_remove.is_empty() {
        println!(
            "{}",
            format!("  Found {} field(s) to remove:", fields_to_remove.len()).yellow()
        );
        for var in &fields_to_remove {
            println!("{}", format!("    - {}", var).yellow());
        }
        println!();

        let mut removed_count = 0;
        for var in &fields_to_remove {
            let delete_cmd = Command::new("op")
                .arg("item")
                .arg("edit")
                .arg(&op_item)
                .arg(&format!("--delete-field={}", var))
                .output();

            if let Ok(output) = delete_cmd {
                if output.status.success() {
                    println!("{}", format!("  ✓ Removed: {}", var).green());
                    removed_count += 1;
                } else {
                    let stderr = String::from_utf8_lossy(&output.stderr);
                    if stderr.contains("delete-field")
                        || stderr.contains("unknown")
                        || stderr.contains("not found")
                    {
                        // Field deletion not supported or field doesn't exist, skip
                        continue;
                    }
                    println!(
                        "{}",
                        format!("  ⚠ Failed to remove {}: {}", var, stderr).yellow()
                    );
                }
            }
        }

        if removed_count > 0 {
            println!();
            println!(
                "{}",
                format!("  ✓ Removed {} field(s) automatically", removed_count).green()
            );
        }

        if removed_count < fields_to_remove.len() {
            println!();
            println!(
                "{}",
                format!(
                    "  ⚠ {} field(s) need to be removed manually",
                    fields_to_remove.len() - removed_count
                )
                .yellow()
            );
            println!(
                "{}",
                "  Use: op item edit <item> --delete-field=<field-label>".yellow()
            );
        }
        println!();
    }

    if fields_to_add.is_empty() && fields_to_remove.is_empty() {
        println!(
            "{}",
            "  ✓ 1Password item is in sync with env.example".green()
        );
    } else {
        println!("{}", "  Summary:".cyan());
        if !fields_to_add.is_empty() {
            println!(
                "{}",
                format!("    - {} field(s) added", fields_to_add.len()).cyan()
            );
        }
        if !fields_to_remove.is_empty() {
            println!(
                "{}",
                format!("    - {} field(s) to remove", fields_to_remove.len()).yellow()
            );
        }
    }

    Ok(())
}

/// Cleanup unused environment variables from 1Password
pub fn cleanup_unused_vars() -> Result<()> {
    println!("{}", "🧹 Cleaning up unused 1Password variables".cyan());
    println!();

    check_op_cli()?;

    let op_item = get_op_item();
    println!("{}", format!("  Using 1Password item: {}", op_item).cyan());
    println!();

    let item_json = get_item_json(&op_item)?;

    // List of unused variables to remove
    let mut unused_vars: Vec<String> = vec![
        "TRAEFIK_IP".to_string(),
        "TRAEFIK_INTERFACE".to_string(),
        "TRAEFIK_SUBNET".to_string(),
        "TRAEFIK_GATEWAY".to_string(),
        "TRAEFIK_HTTP_PORT".to_string(),
        "TRAEFIK_HTTPS_PORT".to_string(),
        "TRAEFIK_DASHBOARD_PORT".to_string(),
        "TRAEFIK_ACME_EMAIL".to_string(), // Replaced by ACME_EMAIL
        "PORTAINER_URL".to_string(),      // Redundant, constructed from PORTAINER_SERVER
        "PORTAINER_HOST".to_string(),     // Replaced by PORTAINER_SERVER
    ];

    // Also remove server-specific redundant variables (e.g., MAPLE_UNRAID_URL, WILLOW_UNRAID_URL)
    // These are auto-constructed from SERVER_LOCAL_IP
    // Also remove SERVER_UNRAID_AUTH_TOKEN (replaced by SERVER_UNRAID_TOKEN)
    for server in ["MAPLE", "WILLOW", "LOKI"] {
        unused_vars.push(format!("{}_UNRAID_URL", server));
        unused_vars.push(format!("{}_UNRAID_AUTH_TOKEN", server));
    }

    // Find fields that exist and should be removed
    let mut fields_to_remove = Vec::new();
    if let Some(fields) = item_json.get("fields").and_then(|f| f.as_array()) {
        for field in fields {
            if let Some(label) = field.get("label").and_then(|l| l.as_str()) {
                if unused_vars.contains(&label.to_string()) {
                    fields_to_remove.push(label.to_string());
                }
            }
        }
    }

    if fields_to_remove.is_empty() {
        println!("{}", "  ✓ No unused variables found".green());
        return Ok(());
    }

    println!(
        "{}",
        format!(
            "  Found {} unused variable(s) to remove:",
            fields_to_remove.len()
        )
        .yellow()
    );
    for var in &fields_to_remove {
        println!("{}", format!("    - {}", var).yellow());
    }
    println!();

    // Try to remove fields using op item edit --delete-field
    let mut removed_count = 0;
    for var in &fields_to_remove {
        let delete_cmd = Command::new("op")
            .arg("item")
            .arg("edit")
            .arg(&op_item)
            .arg(&format!("--delete-field={}", var))
            .output();

        if let Ok(output) = delete_cmd {
            if output.status.success() {
                println!("{}", format!("  ✓ Removed: {}", var).green());
                removed_count += 1;
            } else {
                let stderr = String::from_utf8_lossy(&output.stderr);
                if stderr.contains("delete-field")
                    || stderr.contains("unknown")
                    || stderr.contains("not found")
                {
                    // Field deletion not supported or field doesn't exist, skip
                    continue;
                }
                println!(
                    "{}",
                    format!("  ⚠ Failed to remove {}: {}", var, stderr).yellow()
                );
            }
        }
    }

    if removed_count > 0 {
        println!();
        println!(
            "{}",
            format!("  ✓ Removed {} variable(s) automatically", removed_count).green()
        );
    }

    if removed_count < fields_to_remove.len() {
        println!();
        println!(
            "{}",
            format!(
                "  ⚠ {} variable(s) need to be removed manually",
                fields_to_remove.len() - removed_count
            )
            .yellow()
        );
        println!(
            "{}",
            "  Use: op item edit <item> --delete-field=<field-label>".yellow()
        );
    }

    Ok(())
}
