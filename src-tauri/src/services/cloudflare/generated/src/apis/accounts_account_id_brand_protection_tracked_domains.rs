// API module for path: /accounts/{account_id}/brand-protection/tracked-domains

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn get_accounts_account_id_brand_protection_tracked_domains(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/brand-protection/tracked-domains");
    client.get(&url).send().await?.json().await
}

