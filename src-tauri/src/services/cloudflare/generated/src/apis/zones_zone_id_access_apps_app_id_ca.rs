// API module for path: /zones/{zone_id}/access/apps/{app_id}/ca

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn zone_level_access_short_lived_certificate_c_as_get_a_short_lived_certificate_ca(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/access/apps/{app_id}/ca");
    client.get(&url).send().await?.json().await
}

pub async fn zone_level_access_short_lived_certificate_c_as_create_a_short_lived_certificate_ca(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/access/apps/{app_id}/ca");
    client.post(&url).send().await?.json().await
}

pub async fn zone_level_access_short_lived_certificate_c_as_delete_a_short_lived_certificate_ca(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/access/apps/{app_id}/ca");
    client.delete(&url).send().await?.json().await
}

