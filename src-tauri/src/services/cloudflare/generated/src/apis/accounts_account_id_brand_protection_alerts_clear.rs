// API module for path: /accounts/{account_id}/brand-protection/alerts/clear

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn patch_accounts_account_id_brand_protection_alerts_clear(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/brand-protection/alerts/clear");
    client.patch(&url).send().await?.json().await
}

