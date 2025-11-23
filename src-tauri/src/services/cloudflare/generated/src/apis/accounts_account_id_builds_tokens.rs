// API module for path: /accounts/{account_id}/builds/tokens

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn listBuildTokens(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/builds/tokens");
    client.get(&url).send().await?.json().await
}

pub async fn createBuildToken(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/builds/tokens");
    client.post(&url).send().await?.json().await
}

