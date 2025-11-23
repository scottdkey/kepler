// API module for path: /accounts/{account_id}/logpush/validate/destination

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn delete_accounts_account_id_logpush_validate_destination(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/logpush/validate/destination");
    client.post(&url).send().await?.json().await
}

