// API module for path: /accounts/{account_id}/pipelines/v1/sinks

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn getV4AccountsByAccount_idPipelinesV1Sinks(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/pipelines/v1/sinks");
    client.get(&url).send().await?.json().await
}

pub async fn postV4AccountsByAccount_idPipelinesV1Sinks(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/pipelines/v1/sinks");
    client.post(&url).send().await?.json().await
}

