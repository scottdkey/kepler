// API module for path: /zones/{zone_id}/api_gateway/configuration

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn api_shield_settings_retrieve_information_about_specific_configuration_properties(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/api_gateway/configuration");
    client.get(&url).send().await?.json().await
}

pub async fn api_shield_settings_set_configuration_properties(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/api_gateway/configuration");
    client.put(&url).send().await?.json().await
}

