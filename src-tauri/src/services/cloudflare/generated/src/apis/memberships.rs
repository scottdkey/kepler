// API module for path: /memberships

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn user'_s_account_memberships_list_memberships(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/memberships");
    client.get(&url).send().await?.json().await
}

