// API module for path: /zones/{zone_id}/schema_validation/schemas/{schema_id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn schema_validation_get_schema(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/schema_validation/schemas/{schema_id}");
    client.get(&url).send().await?.json().await
}

pub async fn schema_validation_delete_schema(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/schema_validation/schemas/{schema_id}");
    client.delete(&url).send().await?.json().await
}

pub async fn schema_validation_edit_schema(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/schema_validation/schemas/{schema_id}");
    client.patch(&url).send().await?.json().await
}

