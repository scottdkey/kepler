// API module for path: /accounts/{account_id}/access/gateway_ca/{certificate_id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn access_gateway_ca_delete_an_SSH_ca(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/access/gateway_ca/{certificate_id}");
    client.delete(&url).send().await?.json().await
}

