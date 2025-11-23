// API module for path: /zones/{zone_id}/settings/zaraz/config

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn get_zones_zone_identifier_zaraz_config(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/settings/zaraz/config");
    client.get(&url).send().await?.json().await
}

pub async fn put_zones_zone_identifier_zaraz_config(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/settings/zaraz/config");
    client.put(&url).send().await?.json().await
}

