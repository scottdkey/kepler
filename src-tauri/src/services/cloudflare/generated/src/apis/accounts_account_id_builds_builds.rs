// API module for path: /accounts/{account_id}/builds/builds

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn getBuildsByVersionIds(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/builds/builds");
    client.get(&url).send().await?.json().await
}

