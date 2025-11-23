// API module for path: /accounts/{account_id}/brand-protection/queries/bulk

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn post_accounts_account_id_brand_protection_queries_bulk(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/brand-protection/queries/bulk");
    client.post(&url).send().await?.json().await
}

