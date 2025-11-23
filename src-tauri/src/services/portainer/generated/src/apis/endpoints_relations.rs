// API module for path: /endpoints/relations

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn EndpointUpdateRelations(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/endpoints/relations");
    client.put(&url).send().await?.json().await
}

