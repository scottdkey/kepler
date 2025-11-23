// API module for path: /accounts/{account_id}/magic/cloud/catalog-syncs/{sync_id}/refresh

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn catalog_syncs_refresh(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/magic/cloud/catalog-syncs/{sync_id}/refresh");
    client.post(&url).send().await?.json().await
}

