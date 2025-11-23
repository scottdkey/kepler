// API module for path: /accounts/{account_id}/builds/builds/latest

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn getLatestBuildsByScripts(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/builds/builds/latest");
    client.get(&url).send().await?.json().await
}

