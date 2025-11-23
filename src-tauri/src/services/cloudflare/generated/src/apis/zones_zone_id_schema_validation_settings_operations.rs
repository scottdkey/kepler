// API module for path: /zones/{zone_id}/schema_validation/settings/operations

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn schema_validation_list_per_operation_settings(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/schema_validation/settings/operations");
    client.get(&url).send().await?.json().await
}

pub async fn schema_validation_bulk_edit_per_operation_settings(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/schema_validation/settings/operations");
    client.patch(&url).send().await?.json().await
}

