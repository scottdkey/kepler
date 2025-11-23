// API module for path: /accounts/{account_id}/vectorize/v2/indexes/{index_name}/info

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn vectorize_index_info(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/vectorize/v2/indexes/{index_name}/info");
    client.get(&url).send().await?.json().await
}

