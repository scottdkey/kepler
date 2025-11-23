// API module for path: /accounts/{account_id}/builds/builds/{build_uuid}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn getBuildByUuid(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/builds/builds/{build_uuid}");
    client.get(&url).send().await?.json().await
}

