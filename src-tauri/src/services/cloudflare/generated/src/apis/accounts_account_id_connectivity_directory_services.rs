// API module for path: /accounts/{account_id}/connectivity/directory/services

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn connectivity_services_list(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/connectivity/directory/services");
    client.get(&url).send().await?.json().await
}

pub async fn connectivity_services_post(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/connectivity/directory/services");
    client.post(&url).send().await?.json().await
}

