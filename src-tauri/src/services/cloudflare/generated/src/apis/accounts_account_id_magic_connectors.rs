// API module for path: /accounts/{account_id}/magic/connectors

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn mconn_connector_list(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/magic/connectors");
    client.get(&url).send().await?.json().await
}

pub async fn mconn_connector_create(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/magic/connectors");
    client.post(&url).send().await?.json().await
}

