// API module for path: /zones/{zone_id}/hostnames/settings/{setting_id}/{hostname}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn per_hostname_tls_settings_get(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/hostnames/settings/{setting_id}/{hostname}");
    client.get(&url).send().await?.json().await
}

pub async fn per_hostname_tls_settings_put(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/hostnames/settings/{setting_id}/{hostname}");
    client.put(&url).send().await?.json().await
}

pub async fn per_hostname_tls_settings_delete(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/hostnames/settings/{setting_id}/{hostname}");
    client.delete(&url).send().await?.json().await
}

