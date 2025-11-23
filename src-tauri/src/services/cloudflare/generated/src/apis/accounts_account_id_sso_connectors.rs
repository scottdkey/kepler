// API module for path: /accounts/{account_id}/sso_connectors

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn get_all_sso_connectors(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/sso_connectors");
    client.get(&url).send().await?.json().await
}

pub async fn init_new_sso_connector(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/sso_connectors");
    client.post(&url).send().await?.json().await
}

