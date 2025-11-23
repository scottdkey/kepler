// API module for path: /zones/{zone_id}/api_gateway/user_schemas/{schema_id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn api_shield_schema_validation_retrieve_information_about_specific_schema(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/api_gateway/user_schemas/{schema_id}");
    client.get(&url).send().await?.json().await
}

pub async fn api_shield_schema_delete_a_schema(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/api_gateway/user_schemas/{schema_id}");
    client.delete(&url).send().await?.json().await
}

pub async fn api_shield_schema_validation_enable_validation_for_a_schema(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/api_gateway/user_schemas/{schema_id}");
    client.patch(&url).send().await?.json().await
}

