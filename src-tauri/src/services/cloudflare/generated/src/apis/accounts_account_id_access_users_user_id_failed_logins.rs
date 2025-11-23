// API module for path: /accounts/{account_id}/access/users/{user_id}/failed_logins

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn zero_trust_users_get_failed_logins(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/access/users/{user_id}/failed_logins");
    client.get(&url).send().await?.json().await
}

