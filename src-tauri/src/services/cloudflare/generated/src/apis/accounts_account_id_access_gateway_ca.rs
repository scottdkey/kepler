// API module for path: /accounts/{account_id}/access/gateway_ca

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn access_gateway_ca_list_SSH_ca(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/access/gateway_ca");
    client.get(&url).send().await?.json().await
}

pub async fn access_gateway_ca_add_an_SSH_ca(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/access/gateway_ca");
    client.post(&url).send().await?.json().await
}

