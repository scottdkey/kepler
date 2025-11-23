// API module for path: /accounts/{account_id}/gateway/pacfiles

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn zero_trust_gateway_pacfiles_list(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/gateway/pacfiles");
    client.get(&url).send().await?.json().await
}

pub async fn zero_trust_gateway_pacfiles_create_pacfile(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/gateway/pacfiles");
    client.post(&url).send().await?.json().await
}

