// API module for path: /zones/{zone_id}/settings/{setting_id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn zone_settings_get_single_setting(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/settings/{setting_id}");
    client.get(&url).send().await?.json().await
}

pub async fn zone_settings_edit_single_setting(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/settings/{setting_id}");
    client.patch(&url).send().await?.json().await
}

