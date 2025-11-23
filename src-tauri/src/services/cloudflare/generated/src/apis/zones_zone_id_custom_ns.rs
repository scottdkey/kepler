// API module for path: /zones/{zone_id}/custom_ns

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn account_level_custom_nameservers_usage_for_a_zone_get_account_custom_nameserver_related_zone_metadata(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/custom_ns");
    client.get(&url).send().await?.json().await
}

pub async fn account_level_custom_nameservers_usage_for_a_zone_set_account_custom_nameserver_related_zone_metadata(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/custom_ns");
    client.put(&url).send().await?.json().await
}

