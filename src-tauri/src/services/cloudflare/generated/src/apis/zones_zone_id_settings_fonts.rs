// API module for path: /zones/{zone_id}/settings/fonts

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn zone_settings_get_fonts_setting(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/settings/fonts");
    client.get(&url).send().await?.json().await
}

pub async fn zone_settings_change_fonts_setting(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/settings/fonts");
    client.patch(&url).send().await?.json().await
}

