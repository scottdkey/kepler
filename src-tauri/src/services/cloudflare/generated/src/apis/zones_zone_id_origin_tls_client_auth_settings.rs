// API module for path: /zones/{zone_id}/origin_tls_client_auth/settings

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn zone_level_authenticated_origin_pulls_get_enablement_setting_for_zone(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/origin_tls_client_auth/settings");
    client.get(&url).send().await?.json().await
}

pub async fn zone_level_authenticated_origin_pulls_set_enablement_for_zone(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/origin_tls_client_auth/settings");
    client.put(&url).send().await?.json().await
}

