// API module for path: /accounts/{account_id}/calls/apps/{app_id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn calls_apps_retrieve_app_details(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/calls/apps/{app_id}");
    client.get(&url).send().await?.json().await
}

pub async fn calls_apps_update_app_details(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/calls/apps/{app_id}");
    client.put(&url).send().await?.json().await
}

pub async fn calls_apps_delete_app(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/calls/apps/{app_id}");
    client.delete(&url).send().await?.json().await
}

