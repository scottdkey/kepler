// API module for path: /accounts/{account_id}/cloudforce-one/requests/quota

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn cloudforce_one_request_quota(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/cloudforce-one/requests/quota");
    client.get(&url).send().await?.json().await
}

