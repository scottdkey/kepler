// API module for path: /accounts/{account_id}/dex/commands/devices

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn get_commands_eligible_devices(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/dex/commands/devices");
    client.get(&url).send().await?.json().await
}

