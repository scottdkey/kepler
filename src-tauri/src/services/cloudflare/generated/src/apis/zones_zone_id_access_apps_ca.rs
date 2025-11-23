// API module for path: /zones/{zone_id}/access/apps/ca

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn zone_level_access_short_lived_certificate_c_as_list_short_lived_certificate_c_as(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/access/apps/ca");
    client.get(&url).send().await?.json().await
}

