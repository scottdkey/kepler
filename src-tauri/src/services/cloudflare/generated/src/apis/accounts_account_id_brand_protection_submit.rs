// API module for path: /accounts/{account_id}/brand-protection/submit

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn post_accounts_account_id_brand_protection_submit(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/brand-protection/submit");
    client.post(&url).send().await?.json().await
}

