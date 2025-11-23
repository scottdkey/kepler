// API module for path: /zones/{zone_id}/schema_validation/schemas/{schema_id}/operations

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn schema_validation_extract_operations_from_schema(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/schema_validation/schemas/{schema_id}/operations");
    client.get(&url).send().await?.json().await
}

