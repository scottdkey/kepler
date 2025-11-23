// API module for path: /accounts/{account_id}/cloudforce-one/events/tags

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn get_TagList(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/cloudforce-one/events/tags");
    client.get(&url).send().await?.json().await
}

