// API module for path: /accounts/{account_id}/magic/cloud/catalog-syncs/{sync_id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn catalog_syncs_read(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/magic/cloud/catalog-syncs/{sync_id}");
    client.get(&url).send().await?.json().await
}

pub async fn catalog_syncs_update(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/magic/cloud/catalog-syncs/{sync_id}");
    client.put(&url).send().await?.json().await
}

pub async fn catalog_syncs_delete(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/magic/cloud/catalog-syncs/{sync_id}");
    client.delete(&url).send().await?.json().await
}

pub async fn catalog_syncs_patch(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/magic/cloud/catalog-syncs/{sync_id}");
    client.patch(&url).send().await?.json().await
}

