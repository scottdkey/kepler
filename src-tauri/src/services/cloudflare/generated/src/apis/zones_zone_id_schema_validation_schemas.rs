// API module for path: /zones/{zone_id}/schema_validation/schemas

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn schema_validation_list_schemas_paginated(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/schema_validation/schemas");
    client.get(&url).send().await?.json().await
}

pub async fn schema_validation_create_schema(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/schema_validation/schemas");
    client.post(&url).send().await?.json().await
}

