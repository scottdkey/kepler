// API module for path: /zones/{zone_id}/ssl/universal/settings

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn universal_ssl_settings_for_a_zone_universal_ssl_settings_details(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/ssl/universal/settings");
    client.get(&url).send().await?.json().await
}

pub async fn universal_ssl_settings_for_a_zone_edit_universal_ssl_settings(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/ssl/universal/settings");
    client.patch(&url).send().await?.json().await
}

