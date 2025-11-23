// API module for path: /accounts/{account_id}/devices/policy/{policy_id}/fallback_domains

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn devices_get_local_domain_fallback_list_for_a_device_settings_policy(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/devices/policy/{policy_id}/fallback_domains");
    client.get(&url).send().await?.json().await
}

pub async fn devices_set_local_domain_fallback_list_for_a_device_settings_policy(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/devices/policy/{policy_id}/fallback_domains");
    client.put(&url).send().await?.json().await
}

