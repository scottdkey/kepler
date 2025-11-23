// API module for path: /accounts/{account_id}/dex/fleet-status/live

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn dex_fleet_status_live(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/dex/fleet-status/live");
    client.get(&url).send().await?.json().await
}

