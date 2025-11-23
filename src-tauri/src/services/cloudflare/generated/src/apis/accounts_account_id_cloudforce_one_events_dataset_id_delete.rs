// API module for path: /accounts/{account_id}/cloudforce-one/events/{dataset_id}/delete

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn delete_EventDeleteDO(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/cloudforce-one/events/{dataset_id}/delete");
    client.delete(&url).send().await?.json().await
}

