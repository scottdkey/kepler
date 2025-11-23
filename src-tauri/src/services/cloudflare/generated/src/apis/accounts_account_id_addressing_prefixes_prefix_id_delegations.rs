// API module for path: /accounts/{account_id}/addressing/prefixes/{prefix_id}/delegations

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn ip_address_management_prefix_delegation_list_prefix_delegations(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/addressing/prefixes/{prefix_id}/delegations");
    client.get(&url).send().await?.json().await
}

pub async fn ip_address_management_prefix_delegation_create_prefix_delegation(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/addressing/prefixes/{prefix_id}/delegations");
    client.post(&url).send().await?.json().await
}

