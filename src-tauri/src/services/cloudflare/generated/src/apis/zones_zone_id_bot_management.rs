// API module for path: /zones/{zone_id}/bot_management

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn bot_management_for_a_zone_get_config(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/bot_management");
    client.get(&url).send().await?.json().await
}

pub async fn bot_management_for_a_zone_update_config(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/bot_management");
    client.put(&url).send().await?.json().await
}

