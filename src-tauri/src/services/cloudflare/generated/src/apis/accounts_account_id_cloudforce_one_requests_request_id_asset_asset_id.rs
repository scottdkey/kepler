// API module for path: /accounts/{account_id}/cloudforce-one/requests/{request_id}/asset/{asset_id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn cloudforce_one_request_asset_get(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/cloudforce-one/requests/{request_id}/asset/{asset_id}");
    client.get(&url).send().await?.json().await
}

pub async fn cloudforce_one_request_asset_update(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/cloudforce-one/requests/{request_id}/asset/{asset_id}");
    client.put(&url).send().await?.json().await
}

pub async fn cloudforce_one_request_asset_delete(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/cloudforce-one/requests/{request_id}/asset/{asset_id}");
    client.delete(&url).send().await?.json().await
}

