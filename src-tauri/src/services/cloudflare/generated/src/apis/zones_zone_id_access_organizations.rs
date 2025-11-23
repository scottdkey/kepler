// API module for path: /zones/{zone_id}/access/organizations

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn zone_level_zero_trust_organization_get_your_zero_trust_organization(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/access/organizations");
    client.get(&url).send().await?.json().await
}

pub async fn zone_level_zero_trust_organization_create_your_zero_trust_organization(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/access/organizations");
    client.post(&url).send().await?.json().await
}

pub async fn zone_level_zero_trust_organization_update_your_zero_trust_organization(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/access/organizations");
    client.put(&url).send().await?.json().await
}

