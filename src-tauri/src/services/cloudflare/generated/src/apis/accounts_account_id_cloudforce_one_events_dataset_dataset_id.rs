// API module for path: /accounts/{account_id}/cloudforce-one/events/dataset/{dataset_id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn get_DatasetRead(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/cloudforce-one/events/dataset/{dataset_id}");
    client.get(&url).send().await?.json().await
}

pub async fn post_DatasetUpdate(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/cloudforce-one/events/dataset/{dataset_id}");
    client.post(&url).send().await?.json().await
}

pub async fn delete_DatasetDelete(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/cloudforce-one/events/dataset/{dataset_id}");
    client.delete(&url).send().await?.json().await
}

pub async fn patch_DatasetUpdate(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/cloudforce-one/events/dataset/{dataset_id}");
    client.patch(&url).send().await?.json().await
}

