// API module for path: /accounts/{account_id}/cloudforce-one/scans/config/{config_id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn delete_DeleteScans(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/cloudforce-one/scans/config/{config_id}");
    client.delete(&url).send().await?.json().await
}

pub async fn post_ConfigUpdate(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/cloudforce-one/scans/config/{config_id}");
    client.patch(&url).send().await?.json().await
}

