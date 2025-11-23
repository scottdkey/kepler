// API module for path: /zones/{zone_id}/content-upload-scan/disable

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn waf_content_scanning_disable(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/content-upload-scan/disable");
    client.post(&url).send().await?.json().await
}

