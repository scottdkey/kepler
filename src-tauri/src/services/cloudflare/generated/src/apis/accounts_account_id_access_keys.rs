// API module for path: /accounts/{account_id}/access/keys

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn access_key_configuration_get_the_access_key_configuration(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/access/keys");
    client.get(&url).send().await?.json().await
}

pub async fn access_key_configuration_update_the_access_key_configuration(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/access/keys");
    client.put(&url).send().await?.json().await
}

