// API module for path: /organizations/{organization_id}/members/{member_id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn Members_retrieve(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/organizations/{organization_id}/members/{member_id}");
    client.get(&url).send().await?.json().await
}

pub async fn Members_delete(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/organizations/{organization_id}/members/{member_id}");
    client.delete(&url).send().await?.json().await
}

