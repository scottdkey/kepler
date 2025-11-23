// API module for path: /zones/{zone_id}/content-upload-scan/payloads

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn waf_content_scanning_list_custom_scan_expressions(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/content-upload-scan/payloads");
    client.get(&url).send().await?.json().await
}

pub async fn waf_content_scanning_add_custom_scan_expressions(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/content-upload-scan/payloads");
    client.post(&url).send().await?.json().await
}

