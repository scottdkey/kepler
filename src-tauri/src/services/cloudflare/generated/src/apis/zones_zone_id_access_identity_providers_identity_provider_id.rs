// API module for path: /zones/{zone_id}/access/identity_providers/{identity_provider_id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn zone_level_access_identity_providers_get_an_access_identity_provider(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/access/identity_providers/{identity_provider_id}");
    client.get(&url).send().await?.json().await
}

pub async fn zone_level_access_identity_providers_update_an_access_identity_provider(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/access/identity_providers/{identity_provider_id}");
    client.put(&url).send().await?.json().await
}

pub async fn zone_level_access_identity_providers_delete_an_access_identity_provider(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/access/identity_providers/{identity_provider_id}");
    client.delete(&url).send().await?.json().await
}

