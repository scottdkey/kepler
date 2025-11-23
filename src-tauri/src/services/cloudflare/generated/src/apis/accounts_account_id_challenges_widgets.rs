// API module for path: /accounts/{account_id}/challenges/widgets

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn accounts_turnstile_widgets_list(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/challenges/widgets");
    client.get(&url).send().await?.json().await
}

pub async fn accounts_turnstile_widget_create(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/challenges/widgets");
    client.post(&url).send().await?.json().await
}

