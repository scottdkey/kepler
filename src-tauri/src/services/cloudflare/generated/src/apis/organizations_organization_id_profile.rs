// API module for path: /organizations/{organization_id}/profile

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn Organizations_getProfile(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/organizations/{organization_id}/profile");
    client.get(&url).send().await?.json().await
}

pub async fn Organizations_modifyProfile(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/organizations/{organization_id}/profile");
    client.put(&url).send().await?.json().await
}

