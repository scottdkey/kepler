// API module for path: /zones/{zone_id}/schema_validation/settings/operations/{operation_id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn schema_validation_get_per_operation_setting(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/schema_validation/settings/operations/{operation_id}");
    client.get(&url).send().await?.json().await
}

pub async fn schema_validation_update_per_operation_setting(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/schema_validation/settings/operations/{operation_id}");
    client.put(&url).send().await?.json().await
}

pub async fn schema_validation_delete_per_operation_setting(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/schema_validation/settings/operations/{operation_id}");
    client.delete(&url).send().await?.json().await
}

