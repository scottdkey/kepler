// API module for path: /zones/{zone_id}/email/routing/disable

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn email_routing_settings_disable_email_routing(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/email/routing/disable");
    client.post(&url).send().await?.json().await
}

