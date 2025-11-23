// API module for path: /organizations/{organization_id}/members

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn Members_list(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/organizations/{organization_id}/members");
    client.get(&url).send().await?.json().await
}

pub async fn Members_create(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/organizations/{organization_id}/members");
    client.post(&url).send().await?.json().await
}

