// API module for path: /edge_groups

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn EdgeGroupList(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/edge_groups");
    client.get(&url).send().await?.json().await
}

pub async fn EdgeGroupCreate(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/edge_groups");
    client.post(&url).send().await?.json().await
}

