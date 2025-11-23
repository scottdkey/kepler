// API module for path: /accounts/{account_id}/dex/warp-change-events

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn list_warp_change_events(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/dex/warp-change-events");
    client.get(&url).send().await?.json().await
}

