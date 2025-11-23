// API module for path: /zones/{zone_identifier}/custom_pages/{identifier}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn custom_pages_for_a_zone_get_a_custom_page(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_identifier}/custom_pages/{identifier}");
    client.get(&url).send().await?.json().await
}

pub async fn custom_pages_for_a_zone_update_a_custom_page(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_identifier}/custom_pages/{identifier}");
    client.put(&url).send().await?.json().await
}

