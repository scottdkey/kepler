// API module for path: /accounts/{account_id}/pages/projects/{project_name}/purge_build_cache

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn pages_purge_build_cache(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/pages/projects/{project_name}/purge_build_cache");
    client.post(&url).send().await?.json().await
}

