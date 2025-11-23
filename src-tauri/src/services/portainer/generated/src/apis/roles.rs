// API module for path: /roles

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn RoleList(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/roles");
    client.get(&url).send().await?.json().await
}

