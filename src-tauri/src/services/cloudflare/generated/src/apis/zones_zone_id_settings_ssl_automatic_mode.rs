// API module for path: /zones/{zone_id}/settings/ssl_automatic_mode

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn ssl_detector_automatic_mode_get_enrollment(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/settings/ssl_automatic_mode");
    client.get(&url).send().await?.json().await
}

pub async fn ssl_detector_automatic_mode_patch_enrollment(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/settings/ssl_automatic_mode");
    client.patch(&url).send().await?.json().await
}

