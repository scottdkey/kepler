// API module for path: /zones/{zone_id}/settings

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn zone_settings_get_all_zone_settings(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/settings");
    client.get(&url).send().await?.json().await
}

pub async fn zone_settings_edit_zone_settings_info(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/settings");
    client.patch(&url).send().await?.json().await
}

