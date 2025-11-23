// API module for path: /zones/{zone_id}/managed_headers

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn listManagedTransforms(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/managed_headers");
    client.get(&url).send().await?.json().await
}

pub async fn deleteManagedTransforms(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/managed_headers");
    client.delete(&url).send().await?.json().await
}

pub async fn updateManagedTransforms(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/managed_headers");
    client.patch(&url).send().await?.json().await
}

