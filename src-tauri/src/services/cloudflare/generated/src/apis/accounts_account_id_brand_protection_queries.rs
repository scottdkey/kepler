// API module for path: /accounts/{account_id}/brand-protection/queries

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn get_accounts_account_id_brand_protection_queries(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/brand-protection/queries");
    client.get(&url).send().await?.json().await
}

pub async fn post_accounts_account_id_brand_protection_queries(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/brand-protection/queries");
    client.post(&url).send().await?.json().await
}

pub async fn delete_accounts_account_id_brand_protection_queries(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/brand-protection/queries");
    client.delete(&url).send().await?.json().await
}

pub async fn patch_accounts_account_id_brand_protection_queries(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/brand-protection/queries");
    client.patch(&url).send().await?.json().await
}

