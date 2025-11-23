// API module for path: /organizations/{organization_id}/members:batchCreate

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn Members_batchCreate(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/organizations/{organization_id}/members:batchCreate");
    client.post(&url).send().await?.json().await
}

