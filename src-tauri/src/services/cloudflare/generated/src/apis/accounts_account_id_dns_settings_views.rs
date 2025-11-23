// API module for path: /accounts/{account_id}/dns_settings/views

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn dns_views_for_an_account_list_internal_dns_views(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/dns_settings/views");
    client.get(&url).send().await?.json().await
}

pub async fn dns_views_for_an_account_create_internal_dns_views(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/dns_settings/views");
    client.post(&url).send().await?.json().await
}

