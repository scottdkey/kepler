// API module for path: /accounts/{account_id}/brand-protection/brands

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn get_accounts_account_id_brand_protection_brands(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/brand-protection/brands");
    client.get(&url).send().await?.json().await
}

pub async fn post_accounts_account_id_brand_protection_brands(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/brand-protection/brands");
    client.post(&url).send().await?.json().await
}

pub async fn delete_accounts_account_id_brand_protection_brands(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/brand-protection/brands");
    client.delete(&url).send().await?.json().await
}

