// API module for path: /accounts/{account_id}/magic/cloud/catalog-syncs

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn catalog_syncs_list(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/magic/cloud/catalog-syncs");
    client.get(&url).send().await?.json().await
}

pub async fn catalog_syncs_create(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/magic/cloud/catalog-syncs");
    client.post(&url).send().await?.json().await
}

