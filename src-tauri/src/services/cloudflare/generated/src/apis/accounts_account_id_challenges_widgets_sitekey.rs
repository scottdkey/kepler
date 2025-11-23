// API module for path: /accounts/{account_id}/challenges/widgets/{sitekey}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn accounts_turnstile_widget_get(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/challenges/widgets/{sitekey}");
    client.get(&url).send().await?.json().await
}

pub async fn accounts_turnstile_widget_update(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/challenges/widgets/{sitekey}");
    client.put(&url).send().await?.json().await
}

pub async fn accounts_turnstile_widget_delete(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/challenges/widgets/{sitekey}");
    client.delete(&url).send().await?.json().await
}

