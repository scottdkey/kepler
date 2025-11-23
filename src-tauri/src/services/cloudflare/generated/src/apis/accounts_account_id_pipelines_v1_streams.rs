// API module for path: /accounts/{account_id}/pipelines/v1/streams

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn getV4AccountsByAccount_idPipelinesV1Streams(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/pipelines/v1/streams");
    client.get(&url).send().await?.json().await
}

pub async fn postV4AccountsByAccount_idPipelinesV1Streams(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/pipelines/v1/streams");
    client.post(&url).send().await?.json().await
}

