// API module for path: /accounts/{account_id}/brand-protection/recent-submissions

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn get_accounts_account_id_brand_protection_recent_submissions(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/brand-protection/recent-submissions");
    client.get(&url).send().await?.json().await
}

