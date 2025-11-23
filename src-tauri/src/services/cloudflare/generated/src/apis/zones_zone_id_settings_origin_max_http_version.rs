// API module for path: /zones/{zone_id}/settings/origin_max_http_version

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn zone_cache_settings_get_origin_max_http_version_setting(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/settings/origin_max_http_version");
    client.get(&url).send().await?.json().await
}

pub async fn zone_cache_settings_change_origin_max_http_version_setting(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/settings/origin_max_http_version");
    client.patch(&url).send().await?.json().await
}

