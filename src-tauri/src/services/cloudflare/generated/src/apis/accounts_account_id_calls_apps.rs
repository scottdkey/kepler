// API module for path: /accounts/{account_id}/calls/apps

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn calls_apps_list(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/calls/apps");
    client.get(&url).send().await?.json().await
}

pub async fn calls_apps_create_a_new_app(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/calls/apps");
    client.post(&url).send().await?.json().await
}

