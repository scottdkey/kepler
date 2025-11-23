// API module for path: /accounts/{account_id}/cloudforce-one/requests/priority/{priority_id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn cloudforce_one_priority_get(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/cloudforce-one/requests/priority/{priority_id}");
    client.get(&url).send().await?.json().await
}

pub async fn cloudforce_one_priority_update(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/cloudforce-one/requests/priority/{priority_id}");
    client.put(&url).send().await?.json().await
}

pub async fn cloudforce_one_priority_delete(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/cloudforce-one/requests/priority/{priority_id}");
    client.delete(&url).send().await?.json().await
}

