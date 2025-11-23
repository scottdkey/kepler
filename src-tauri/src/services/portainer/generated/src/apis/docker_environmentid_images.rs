// API module for path: /docker/{environmentId}/images

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn dockerImagesList(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/docker/{environmentId}/images");
    client.get(&url).send().await?.json().await
}

