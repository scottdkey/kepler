// 1Password CLI client utilities
use anyhow::{Context, Result};
use std::process::Command;

/// Check if 1Password CLI is available and signed in
pub fn check_op_cli() -> Result<()> {
    if Command::new("op").arg("--version").output().is_err() {
        anyhow::bail!("1Password CLI (op) not found. Please install it first.");
    }

    let signin_check = Command::new("op").arg("whoami").output();
    if signin_check.is_err() || !signin_check.as_ref().unwrap().status.success() {
        anyhow::bail!("1Password CLI not signed in. Please run 'op signin' first.");
    }

    Ok(())
}

/// Get the 1Password item name from environment or auto-detect
pub fn get_op_item() -> String {
    std::env::var("OP_ITEM").unwrap_or_else(|_| {
        // Try automations/homelab-env first
        if Command::new("op")
            .arg("item")
            .arg("get")
            .arg("automatons/homelab-env")
            .arg("--format")
            .arg("json")
            .output()
            .is_ok()
        {
            "automatons/homelab-env".to_string()
        } else {
            "homelab-env".to_string()
        }
    })
}

/// Get a 1Password item as JSON
pub fn get_item_json(op_item: &str) -> Result<serde_json::Value> {
    let get_cmd = Command::new("op")
        .arg("item")
        .arg("get")
        .arg(op_item)
        .arg("--format")
        .arg("json")
        .output()
        .context("Failed to get 1Password item")?;

    if !get_cmd.status.success() {
        anyhow::bail!("Failed to read 1Password item: {}", op_item);
    }

    let item_json: serde_json::Value =
        serde_json::from_slice(&get_cmd.stdout).context("Failed to parse 1Password item JSON")?;

    Ok(item_json)
}

/// Extract all fields from a 1Password item
pub fn extract_fields(item_json: &serde_json::Value) -> Vec<(String, String)> {
    let mut fields: Vec<(String, String)> = Vec::new();

    // Extract fields from top-level fields array
    if let Some(fields_array) = item_json.get("fields").and_then(|f| f.as_array()) {
        for field in fields_array {
            if let (Some(label), Some(value_obj)) = (
                field.get("label").and_then(|l| l.as_str()),
                field.get("value"),
            ) {
                let value = if let Some(value_str) = value_obj.as_str() {
                    value_str.trim().to_string()
                } else if let Some(value_obj) = value_obj.as_object() {
                    value_obj
                        .get("value")
                        .and_then(|v| v.as_str())
                        .map(|s| s.trim().to_string())
                        .unwrap_or_default()
                } else {
                    continue;
                };

                // Store field name and value (use empty string if value is empty/placeholder)
                let display_value = if value.is_empty() || value == "placeholder" {
                    String::new()
                } else {
                    value
                };
                fields.push((label.to_string(), display_value));
            }
        }
    }

    // Also check sections (1Password items can have sections with fields)
    if let Some(sections) = item_json.get("sections").and_then(|s| s.as_array()) {
        for section in sections {
            if let Some(section_fields) = section.get("fields").and_then(|f| f.as_array()) {
                for field in section_fields {
                    if let (Some(label), Some(value_obj)) = (
                        field.get("label").and_then(|l| l.as_str()),
                        field.get("value"),
                    ) {
                        let value = if let Some(value_str) = value_obj.as_str() {
                            value_str.trim().to_string()
                        } else if let Some(value_obj) = value_obj.as_object() {
                            value_obj
                                .get("value")
                                .and_then(|v| v.as_str())
                                .map(|s| s.trim().to_string())
                                .unwrap_or_default()
                        } else {
                            continue;
                        };

                        let display_value = if value.is_empty() || value == "placeholder" {
                            String::new()
                        } else {
                            value
                        };
                        fields.push((label.to_string(), display_value));
                    }
                }
            }
        }
    }

    fields
}
