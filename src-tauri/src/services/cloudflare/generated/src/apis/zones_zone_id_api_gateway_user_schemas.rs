// API module for path: /zones/{zone_id}/api_gateway/user_schemas

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn api_shield_schema_validation_retrieve_information_about_all_schemas(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/api_gateway/user_schemas");
    client.get(&url).send().await?.json().await
}

pub async fn api_shield_schema_validation_post_schema(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/api_gateway/user_schemas");
    client.post(&url).send().await?.json().await
}

