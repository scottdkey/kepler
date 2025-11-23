// API module for path: /accounts/{account_id}/logpush/validate/origin

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn post_accounts_account_id_logpush_validate_origin(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/logpush/validate/origin");
    client.post(&url).send().await?.json().await
}

