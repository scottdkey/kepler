// API module for path: /accounts/{account_id}/cloudforce-one/requests/types

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn cloudforce_one_request_types(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/cloudforce-one/requests/types");
    client.get(&url).send().await?.json().await
}

