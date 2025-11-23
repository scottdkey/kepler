// API module for path: /accounts/{account_id}/access/users/{user_id}/last_seen_identity

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn zero_trust_users_get_last_seen_identity(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/access/users/{user_id}/last_seen_identity");
    client.get(&url).send().await?.json().await
}

