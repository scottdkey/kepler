// API module for path: /zones/{zone_id}/hostnames/settings/{setting_id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn per_hostname_tls_settings_list(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/hostnames/settings/{setting_id}");
    client.get(&url).send().await?.json().await
}

