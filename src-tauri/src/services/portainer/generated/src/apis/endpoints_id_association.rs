// API module for path: /endpoints/{id}/association

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn EndpointAssociationDelete(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/endpoints/{id}/association");
    client.put(&url).send().await?.json().await
}

