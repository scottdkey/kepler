// API module for path: /accounts/{account_id}/gateway/lists/{list_id}/items

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn zero_trust_lists_zero_trust_list_items(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/gateway/lists/{list_id}/items");
    client.get(&url).send().await?.json().await
}

