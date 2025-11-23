// API module for path: /zones/{zone_id}/settings/aegis

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn zone_cache_settings_get_aegis_setting(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/settings/aegis");
    client.get(&url).send().await?.json().await
}

pub async fn zone_cache_settings_change_aegis_setting(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/settings/aegis");
    client.patch(&url).send().await?.json().await
}

