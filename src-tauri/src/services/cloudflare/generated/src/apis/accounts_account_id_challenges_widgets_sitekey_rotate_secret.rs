// API module for path: /accounts/{account_id}/challenges/widgets/{sitekey}/rotate_secret

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn accounts_turnstile_widget_rotate_secret(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/challenges/widgets/{sitekey}/rotate_secret");
    client.post(&url).send().await?.json().await
}

