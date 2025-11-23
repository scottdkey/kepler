// API module for path: /accounts/{account_id}/logpush/ownership/validate

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn post_accounts_account_id_logpush_ownership_validate(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/logpush/ownership/validate");
    client.post(&url).send().await?.json().await
}

