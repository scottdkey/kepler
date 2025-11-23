// API module for path: /tags/{id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn TagDelete(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/tags/{id}");
    client.delete(&url).send().await?.json().await
}

