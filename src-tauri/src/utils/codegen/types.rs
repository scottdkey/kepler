// Type utilities for GraphQL schema processing
use anyhow::Result;
use serde_json::Value;
use std::collections::{HashMap, HashSet};

/// Extract all types from the schema
pub fn extract_all_types(schema: &Value) -> Result<HashMap<String, Value>> {
    let mut types_map = HashMap::new();

    if let Some(data) = schema.get("data") {
        if let Some(schema_obj) = data.get("__schema") {
            if let Some(types) = schema_obj.get("types").and_then(|t| t.as_array()) {
                for type_def in types {
                    if let Some(name) = type_def.get("name").and_then(|n| n.as_str()) {
                        types_map.insert(name.to_string(), type_def.clone());
                    }
                }
            }
        }
    }

    Ok(types_map)
}

/// Check if a type should be generated
pub fn should_generate_type(_type_name: &str, type_def: &Value) -> bool {
    // Skip introspection types
    if let Some(name) = type_def.get("name").and_then(|n| n.as_str()) {
        if name.starts_with("__") {
            return false;
        }
    }

    // Skip scalars (they're handled separately)
    if let Some(kind) = type_def.get("kind").and_then(|k| k.as_str()) {
        if kind == "SCALAR" {
            return false;
        }
    }

    true
}

/// Check if a type reference is non-null
pub fn is_non_null_type(type_ref: Option<&Value>) -> bool {
    if let Some(tr) = type_ref {
        if let Some(kind) = tr.get("kind").and_then(|k| k.as_str()) {
            return kind == "NON_NULL";
        }
    }
    false
}

/// Collect type dependencies from a type string
pub fn collect_type_dependencies_from_type_string(
    type_string: &str,
    _types_map: &HashMap<String, Value>,
    dependencies: &mut HashSet<String>,
) {
    // Parse the type string to extract the base type name
    let mut type_str = type_string.to_string();

    // Remove list and non-null wrappers
    while type_str.starts_with('[') && type_str.ends_with(']') {
        type_str = type_str
            .trim_start_matches('[')
            .trim_end_matches(']')
            .to_string();
    }
    while type_str.ends_with('!') {
        type_str = type_str.trim_end_matches('!').to_string();
    }

    // Add the base type to dependencies if it's not a scalar
    if !matches!(
        type_str.as_str(),
        "String"
            | "Int"
            | "Float"
            | "Boolean"
            | "ID"
            | "DateTime"
            | "Datetime"
            | "BigInt"
            | "Bigint"
            | "JSON"
            | "Json"
    ) {
        dependencies.insert(type_str);
    }
}
