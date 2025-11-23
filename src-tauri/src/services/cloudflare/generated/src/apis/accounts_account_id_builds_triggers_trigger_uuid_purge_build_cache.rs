// API module for path: /accounts/{account_id}/builds/triggers/{trigger_uuid}/purge_build_cache

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn purgeBuildCache(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/builds/triggers/{trigger_uuid}/purge_build_cache");
    client.post(&url).send().await?.json().await
}

