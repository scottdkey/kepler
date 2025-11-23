// API module for path: /accounts/{account_id}/gateway/categories

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn zero_trust_gateway_categories_list_categories(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/gateway/categories");
    client.get(&url).send().await?.json().await
}

