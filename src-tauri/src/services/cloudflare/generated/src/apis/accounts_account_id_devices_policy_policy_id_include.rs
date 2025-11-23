// API module for path: /accounts/{account_id}/devices/policy/{policy_id}/include

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn devices_get_split_tunnel_include_list_for_a_device_settings_policy(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/devices/policy/{policy_id}/include");
    client.get(&url).send().await?.json().await
}

pub async fn devices_set_split_tunnel_include_list_for_a_device_settings_policy(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/devices/policy/{policy_id}/include");
    client.put(&url).send().await?.json().await
}

