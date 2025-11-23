// API module for path: /accounts/{account_id}/cloudforce-one/events/create/bulk

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn post_EventCreateBulk(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/cloudforce-one/events/create/bulk");
    client.post(&url).send().await?.json().await
}

