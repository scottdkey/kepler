// API module for path: /accounts/{account_id}/access/apps/{app_id}/revoke_tokens

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn access_applications_revoke_service_tokens(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/access/apps/{app_id}/revoke_tokens");
    client.post(&url).send().await?.json().await
}

