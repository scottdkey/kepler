// API module for path: /accounts/{account_id}/sso_connectors/{sso_connector_id}/begin_verification

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn begin_sso_connector_verification(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/sso_connectors/{sso_connector_id}/begin_verification");
    client.post(&url).send().await?.json().await
}

