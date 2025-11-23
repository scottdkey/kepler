// API module for path: /zones/{zone_id}/content-upload-scan/payloads/{expression_id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn waf_content_scanning_delete_custom_scan_expressions(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/content-upload-scan/payloads/{expression_id}");
    client.delete(&url).send().await?.json().await
}

