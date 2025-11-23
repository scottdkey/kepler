// API module for path: /zones/{zone_id}/bot_management/feedback

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn bot_management_zone_feedback_list(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/bot_management/feedback");
    client.get(&url).send().await?.json().await
}

pub async fn bot_management_zone_feedback_create(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/bot_management/feedback");
    client.post(&url).send().await?.json().await
}

