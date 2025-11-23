// API module for path: /endpoint_groups/{id}/endpoints/{endpointId}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn EndpointGroupAddEndpoint(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/endpoint_groups/{id}/endpoints/{endpointId}");
    client.put(&url).send().await?.json().await
}

pub async fn EndpointGroupDeleteEndpoint(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/endpoint_groups/{id}/endpoints/{endpointId}");
    client.delete(&url).send().await?.json().await
}

