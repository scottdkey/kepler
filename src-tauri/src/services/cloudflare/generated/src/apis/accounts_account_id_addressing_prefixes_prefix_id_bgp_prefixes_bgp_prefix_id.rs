// API module for path: /accounts/{account_id}/addressing/prefixes/{prefix_id}/bgp/prefixes/{bgp_prefix_id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn ip_address_management_prefixes_fetch_bgp_prefix(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/addressing/prefixes/{prefix_id}/bgp/prefixes/{bgp_prefix_id}");
    client.get(&url).send().await?.json().await
}

pub async fn ip_address_management_prefixes_delete_bgp_prefix(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/addressing/prefixes/{prefix_id}/bgp/prefixes/{bgp_prefix_id}");
    client.delete(&url).send().await?.json().await
}

pub async fn ip_address_management_prefixes_update_bgp_prefix(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/addressing/prefixes/{prefix_id}/bgp/prefixes/{bgp_prefix_id}");
    client.patch(&url).send().await?.json().await
}

