// API module for path: /accounts/{account_id}/cloudforce-one/events/tags/create

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn post_TagCreate(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/cloudforce-one/events/tags/create");
    client.post(&url).send().await?.json().await
}

