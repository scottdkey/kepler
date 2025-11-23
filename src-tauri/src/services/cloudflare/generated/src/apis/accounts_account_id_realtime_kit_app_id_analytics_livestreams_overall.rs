// API module for path: /accounts/{account_id}/realtime/kit/{app_id}/analytics/livestreams/overall

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn get_livestream_analytics_complete(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/realtime/kit/{app_id}/analytics/livestreams/overall");
    client.get(&url).send().await?.json().await
}

