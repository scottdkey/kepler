// API module for path: /accounts/{account_id}/magic/connectors/{connector_id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn mconn_connector_fetch(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/magic/connectors/{connector_id}");
    client.get(&url).send().await?.json().await
}

pub async fn mconn_connector_replace(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/magic/connectors/{connector_id}");
    client.put(&url).send().await?.json().await
}

pub async fn mconn_connector_delete(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/magic/connectors/{connector_id}");
    client.delete(&url).send().await?.json().await
}

pub async fn mconn_connector_update(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/magic/connectors/{connector_id}");
    client.patch(&url).send().await?.json().await
}

