// API module for path: /accounts/{account_id}/builds/account/limits

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn getAccountLimits(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/builds/account/limits");
    client.get(&url).send().await?.json().await
}

