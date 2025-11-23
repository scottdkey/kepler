// API module for path: /endpoint_groups

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn EndpointGroupList(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/endpoint_groups");
    client.get(&url).send().await?.json().await
}

pub async fn post_endpoint_groups(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/endpoint_groups");
    client.post(&url).send().await?.json().await
}

