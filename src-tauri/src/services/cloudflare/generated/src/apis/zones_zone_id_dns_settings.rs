// API module for path: /zones/{zone_id}/dns_settings

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn dns_settings_for_a_zone_list_dns_settings(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/dns_settings");
    client.get(&url).send().await?.json().await
}

pub async fn dns_settings_for_a_zone_update_dns_settings(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/dns_settings");
    client.patch(&url).send().await?.json().await
}

