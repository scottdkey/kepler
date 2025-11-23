// API module for path: /accounts/{account_id}/addressing/prefixes/{prefix_id}/bgp/prefixes

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn ip_address_management_prefixes_list_bgp_prefixes(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/addressing/prefixes/{prefix_id}/bgp/prefixes");
    client.get(&url).send().await?.json().await
}

pub async fn ip_address_management_prefixes_create_bgp_prefix(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/addressing/prefixes/{prefix_id}/bgp/prefixes");
    client.post(&url).send().await?.json().await
}

