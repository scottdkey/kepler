// API module for path: /endpoint_groups/{id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn get_endpoint_groups_id(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/endpoint_groups/{id}");
    client.get(&url).send().await?.json().await
}

pub async fn EndpointGroupUpdate(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/endpoint_groups/{id}");
    client.put(&url).send().await?.json().await
}

pub async fn EndpointGroupDelete(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/endpoint_groups/{id}");
    client.delete(&url).send().await?.json().await
}

