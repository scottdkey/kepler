// API module for path: /accounts/{account_id}/connectivity/directory/services/{service_id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn connectivity_services_get(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/connectivity/directory/services/{service_id}");
    client.get(&url).send().await?.json().await
}

pub async fn connectivity_services_put(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/connectivity/directory/services/{service_id}");
    client.put(&url).send().await?.json().await
}

pub async fn connectivity_services_delete(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/connectivity/directory/services/{service_id}");
    client.delete(&url).send().await?.json().await
}

