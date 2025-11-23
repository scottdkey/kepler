// API module for path: /accounts/{account_id}/addressing/prefixes/{prefix_id}/delegations/{delegation_id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn ip_address_management_prefix_delegation_delete_prefix_delegation(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/addressing/prefixes/{prefix_id}/delegations/{delegation_id}");
    client.delete(&url).send().await?.json().await
}

