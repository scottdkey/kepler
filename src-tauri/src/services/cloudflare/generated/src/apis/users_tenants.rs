// API module for path: /users/tenants

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn User_listUserTenants(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/users/tenants");
    client.get(&url).send().await?.json().await
}

