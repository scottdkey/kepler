// API module for path: /accounts/{account_id}/cloudforce-one/events/dataset/{dataset_id}/indicators/create

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn post_IndicatorCreate(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/cloudforce-one/events/dataset/{dataset_id}/indicators/create");
    client.post(&url).send().await?.json().await
}

