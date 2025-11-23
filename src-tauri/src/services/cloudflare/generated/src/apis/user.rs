// API module for path: /user

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn user_user_details(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/user");
    client.get(&url).send().await?.json().await
}

pub async fn user_edit_user(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/user");
    client.patch(&url).send().await?.json().await
}

