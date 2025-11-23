// API module for path: /accounts/{account_id}/pipelines/v1/streams/{stream_id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn getV4AccountsByAccount_idPipelinesV1StreamsByStream_id(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/pipelines/v1/streams/{stream_id}");
    client.get(&url).send().await?.json().await
}

pub async fn deleteV4AccountsByAccount_idPipelinesV1StreamsByStream_id(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/pipelines/v1/streams/{stream_id}");
    client.delete(&url).send().await?.json().await
}

pub async fn patchV4AccountsByAccount_idPipelinesV1StreamsByStream_id(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/pipelines/v1/streams/{stream_id}");
    client.patch(&url).send().await?.json().await
}

