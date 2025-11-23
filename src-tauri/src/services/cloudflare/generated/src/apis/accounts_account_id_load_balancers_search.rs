// API module for path: /accounts/{account_id}/load_balancers/search

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn account_load_balancer_search_search_resources(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/load_balancers/search");
    client.get(&url).send().await?.json().await
}

