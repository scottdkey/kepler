// API module for path: /zones/{zone_id}/email/routing

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn email_routing_settings_get_email_routing_settings(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/email/routing");
    client.get(&url).send().await?.json().await
}

