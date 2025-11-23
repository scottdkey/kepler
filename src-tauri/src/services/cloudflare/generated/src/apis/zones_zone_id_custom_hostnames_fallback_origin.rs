// API module for path: /zones/{zone_id}/custom_hostnames/fallback_origin

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn custom_hostname_fallback_origin_for_a_zone_get_fallback_origin_for_custom_hostnames(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/custom_hostnames/fallback_origin");
    client.get(&url).send().await?.json().await
}

pub async fn custom_hostname_fallback_origin_for_a_zone_update_fallback_origin_for_custom_hostnames(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/custom_hostnames/fallback_origin");
    client.put(&url).send().await?.json().await
}

pub async fn custom_hostname_fallback_origin_for_a_zone_delete_fallback_origin_for_custom_hostnames(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/custom_hostnames/fallback_origin");
    client.delete(&url).send().await?.json().await
}

