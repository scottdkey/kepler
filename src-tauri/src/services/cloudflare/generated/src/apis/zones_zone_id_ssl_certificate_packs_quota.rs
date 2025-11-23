// API module for path: /zones/{zone_id}/ssl/certificate_packs/quota

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn certificate_packs_get_certificate_pack_quotas(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/ssl/certificate_packs/quota");
    client.get(&url).send().await?.json().await
}

