// API module for path: /organizations

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn Organization_listOrganizations(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/organizations");
    client.get(&url).send().await?.json().await
}

pub async fn Organizations_createUserOrganization(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/organizations");
    client.post(&url).send().await?.json().await
}

