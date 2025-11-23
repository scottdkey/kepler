// API module for path: /zones/{zone_id}/api_gateway/user_schemas/hosts

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn api_shield_schema_validation_retrieve_user_schema_hosts(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/api_gateway/user_schemas/hosts");
    client.get(&url).send().await?.json().await
}

