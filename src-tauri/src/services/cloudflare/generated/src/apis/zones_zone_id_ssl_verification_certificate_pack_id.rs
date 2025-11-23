// API module for path: /zones/{zone_id}/ssl/verification/{certificate_pack_id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn ssl_verification_edit_ssl_certificate_pack_validation_method(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/ssl/verification/{certificate_pack_id}");
    client.patch(&url).send().await?.json().await
}

