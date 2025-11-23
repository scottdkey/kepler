// API module for path: /zones/{zone_id}/api_gateway/user_schemas/{schema_id}/operations

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn api_shield_schema_validation_extract_operations_from_schema(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/api_gateway/user_schemas/{schema_id}/operations");
    client.get(&url).send().await?.json().await
}

