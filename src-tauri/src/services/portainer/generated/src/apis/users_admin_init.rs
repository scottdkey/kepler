// API module for path: /users/admin/init

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn UserAdminInit(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/users/admin/init");
    client.post(&url).send().await?.json().await
}

