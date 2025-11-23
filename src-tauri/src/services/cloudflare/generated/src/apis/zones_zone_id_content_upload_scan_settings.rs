// API module for path: /zones/{zone_id}/content-upload-scan/settings

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn waf_content_scanning_get_status(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/content-upload-scan/settings");
    client.get(&url).send().await?.json().await
}

pub async fn waf_content_scanning_update_settings(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/content-upload-scan/settings");
    client.put(&url).send().await?.json().await
}

