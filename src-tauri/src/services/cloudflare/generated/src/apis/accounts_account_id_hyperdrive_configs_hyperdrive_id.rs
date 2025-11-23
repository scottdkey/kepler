// API module for path: /accounts/{account_id}/hyperdrive/configs/{hyperdrive_id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn get_hyperdrive(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/hyperdrive/configs/{hyperdrive_id}");
    client.get(&url).send().await?.json().await
}

pub async fn update_hyperdrive(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/hyperdrive/configs/{hyperdrive_id}");
    client.put(&url).send().await?.json().await
}

pub async fn delete_hyperdrive(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/hyperdrive/configs/{hyperdrive_id}");
    client.delete(&url).send().await?.json().await
}

pub async fn patch_hyperdrive(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/hyperdrive/configs/{hyperdrive_id}");
    client.patch(&url).send().await?.json().await
}

