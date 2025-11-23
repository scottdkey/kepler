// API module for path: /accounts/{account_id}/access/identity_providers

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn access_identity_providers_list_access_identity_providers(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/access/identity_providers");
    client.get(&url).send().await?.json().await
}

pub async fn access_identity_providers_add_an_access_identity_provider(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/access/identity_providers");
    client.post(&url).send().await?.json().await
}

