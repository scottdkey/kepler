// API module for path: /users/admin/check

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn UserAdminCheck(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/users/admin/check");
    client.get(&url).send().await?.json().await
}

