// API module for path: /organizations/{organization_id}/accounts

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn Organizations_getAccounts(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/organizations/{organization_id}/accounts");
    client.get(&url).send().await?.json().await
}

