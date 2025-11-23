// API module for path: /zones/{zone_id}/ssl/certificate_packs/{certificate_pack_id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn certificate_packs_get_certificate_pack(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/ssl/certificate_packs/{certificate_pack_id}");
    client.get(&url).send().await?.json().await
}

pub async fn certificate_packs_delete_advanced_certificate_manager_certificate_pack(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/ssl/certificate_packs/{certificate_pack_id}");
    client.delete(&url).send().await?.json().await
}

pub async fn certificate_packs_restart_validation_for_advanced_certificate_manager_certificate_pack(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/ssl/certificate_packs/{certificate_pack_id}");
    client.patch(&url).send().await?.json().await
}

