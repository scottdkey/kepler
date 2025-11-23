// API module for path: /accounts/{account_id}/devices/policy/exclude

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn devices_get_split_tunnel_exclude_list(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/devices/policy/exclude");
    client.get(&url).send().await?.json().await
}

pub async fn devices_set_split_tunnel_exclude_list(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/devices/policy/exclude");
    client.put(&url).send().await?.json().await
}

