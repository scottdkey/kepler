// API module for path: /accounts/{account_id}/access/organizations/doh

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn zero_trust_organization_get_your_zero_trust_organization_doh_settings(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/access/organizations/doh");
    client.get(&url).send().await?.json().await
}

pub async fn zero_trust_organization_update_your_zero_trust_organization_doh_settings(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/access/organizations/doh");
    client.put(&url).send().await?.json().await
}

