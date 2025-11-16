use anyhow::Result;
use serde_json::Value;
use std::collections::HashMap;

/// Represents a GraphQL field/operation
#[derive(Debug, Clone)]
pub struct GraphQLField {
    pub name: String,
    #[allow(dead_code)] // Used for documentation and future codegen
    pub description: Option<String>,
    pub args: Vec<GraphQLArgument>,
    #[allow(dead_code)] // Used for query building
    pub return_type: String,
    #[allow(dead_code)] // Used for filtering deprecated operations
    pub is_deprecated: bool,
}

/// Represents a GraphQL argument
#[derive(Debug, Clone)]
pub struct GraphQLArgument {
    pub name: String,
    pub arg_type: String,
    #[allow(dead_code)] // Used for documentation
    pub description: Option<String>,
    pub default_value: Option<String>,
}

/// Parsed GraphQL schema from introspection
#[derive(Debug, Clone)]
pub struct GraphQLSchema {
    pub queries: HashMap<String, GraphQLField>,
    pub mutations: HashMap<String, GraphQLField>,
    #[allow(dead_code)] // Used for type resolution and future features
    pub types: HashMap<String, Value>,
}

impl GraphQLSchema {
    /// Parse schema from introspection response
    pub fn from_introspection(introspection: &Value) -> Result<Self> {
        let mut queries = HashMap::new();
        let mut mutations = HashMap::new();
        let mut types = HashMap::new();

        // Check for errors first
        if let Some(errors) = introspection.get("errors") {
            if let Some(errors_array) = errors.as_array() {
                if !errors_array.is_empty() {
                    let error_messages: Vec<String> = errors_array
                        .iter()
                        .filter_map(|e| e.get("message").and_then(|m| m.as_str()))
                        .map(|s| s.to_string())
                        .collect();
                    anyhow::bail!(
                        "GraphQL introspection errors: {}",
                        error_messages.join(", ")
                    );
                }
            }
        }

        let schema = introspection
            .get("data")
            .and_then(|d| d.get("__schema"))
            .ok_or_else(|| anyhow::anyhow!("Missing __schema in introspection response"))?;

        // Extract types
        if let Some(types_array) = schema.get("types").and_then(|t| t.as_array()) {
            for type_def in types_array {
                if let Some(name) = type_def.get("name").and_then(|n| n.as_str()) {
                    types.insert(name.to_string(), type_def.clone());
                }
            }
        }

        // Extract queries - try to get from queryType first, then fallback to looking for Query type
        if let Some(query_type) = schema.get("queryType") {
            if let Some(query_type_name) = query_type.get("name").and_then(|n| n.as_str()) {
                if let Some(query_type_def) = types.get(query_type_name) {
                    if let Some(fields) = query_type_def.get("fields").and_then(|f| f.as_array()) {
                        for field in fields {
                            if let Some(field_info) = Self::parse_field(field) {
                                queries.insert(field_info.name.clone(), field_info);
                            }
                        }
                    }
                } else {
                    // Fallback: query type not in types array, try to get fields directly from queryType
                    if let Some(fields) = query_type.get("fields").and_then(|f| f.as_array()) {
                        for field in fields {
                            if let Some(field_info) = Self::parse_field(field) {
                                queries.insert(field_info.name.clone(), field_info);
                            }
                        }
                    }
                }
            }
        }

        // Extract mutations - try to get from mutationType first, then fallback to looking for Mutation type
        if let Some(mutation_type) = schema.get("mutationType") {
            if let Some(mutation_type_name) = mutation_type.get("name").and_then(|n| n.as_str()) {
                if let Some(mutation_type_def) = types.get(mutation_type_name) {
                    if let Some(fields) = mutation_type_def.get("fields").and_then(|f| f.as_array())
                    {
                        for field in fields {
                            if let Some(field_info) = Self::parse_field(field) {
                                mutations.insert(field_info.name.clone(), field_info);
                            }
                        }
                    }
                } else {
                    // Fallback: mutation type not in types array, try to get fields directly from mutationType
                    if let Some(fields) = mutation_type.get("fields").and_then(|f| f.as_array()) {
                        for field in fields {
                            if let Some(field_info) = Self::parse_field(field) {
                                mutations.insert(field_info.name.clone(), field_info);
                            }
                        }
                    }
                }
            }
        }

        Ok(Self {
            queries,
            mutations,
            types,
        })
    }

    fn parse_field(field: &Value) -> Option<GraphQLField> {
        let name = field.get("name")?.as_str()?.to_string();
        let description = field
            .get("description")
            .and_then(|d| d.as_str())
            .map(|s| s.to_string());

        let args = field
            .get("args")
            .and_then(|a| a.as_array())
            .map(|args_array| {
                args_array
                    .iter()
                    .filter_map(|arg| Self::parse_argument(arg))
                    .collect()
            })
            .unwrap_or_default();

        let return_type = Self::extract_type_name(field.get("type")?);
        let is_deprecated = field
            .get("isDeprecated")
            .and_then(|d| d.as_bool())
            .unwrap_or(false);

        Some(GraphQLField {
            name,
            description,
            args,
            return_type,
            is_deprecated,
        })
    }

    fn parse_argument(arg: &Value) -> Option<GraphQLArgument> {
        let name = arg.get("name")?.as_str()?.to_string();
        let arg_type = Self::extract_type_name(arg.get("type")?);
        let description = arg
            .get("description")
            .and_then(|d| d.as_str())
            .map(|s| s.to_string());
        let default_value = arg
            .get("defaultValue")
            .and_then(|d| d.as_str())
            .map(|s| s.to_string());

        Some(GraphQLArgument {
            name,
            arg_type,
            description,
            default_value,
        })
    }

    fn extract_type_name(type_ref: &Value) -> String {
        Self::extract_type_name_recursive(type_ref, false)
    }

    fn extract_type_name_recursive(type_ref: &Value, in_list: bool) -> String {
        let kind = type_ref
            .get("kind")
            .and_then(|k| k.as_str())
            .unwrap_or("UNKNOWN");

        match kind {
            "NON_NULL" => {
                if let Some(of_type) = type_ref.get("ofType") {
                    Self::extract_type_name_recursive(of_type, in_list) + "!"
                } else {
                    "Unknown!".to_string()
                }
            }
            "LIST" => {
                if let Some(of_type) = type_ref.get("ofType") {
                    let inner = Self::extract_type_name_recursive(of_type, true);
                    format!("[{}]", inner)
                } else {
                    "[Unknown]".to_string()
                }
            }
            _ => {
                // Base type (SCALAR, OBJECT, etc.)
                if let Some(name) = type_ref.get("name").and_then(|n| n.as_str()) {
                    name.to_string()
                } else {
                    "Unknown".to_string()
                }
            }
        }
    }
}
