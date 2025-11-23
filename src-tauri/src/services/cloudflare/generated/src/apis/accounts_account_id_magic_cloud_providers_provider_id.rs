// API module for path: /accounts/{account_id}/magic/cloud/providers/{provider_id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn providers_read(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/magic/cloud/providers/{provider_id}");
    client.get(&url).send().await?.json().await
}

pub async fn providers_update(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/magic/cloud/providers/{provider_id}");
    client.put(&url).send().await?.json().await
}

pub async fn providers_delete(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/magic/cloud/providers/{provider_id}");
    client.delete(&url).send().await?.json().await
}

pub async fn providers_patch(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/magic/cloud/providers/{provider_id}");
    client.patch(&url).send().await?.json().await
}

