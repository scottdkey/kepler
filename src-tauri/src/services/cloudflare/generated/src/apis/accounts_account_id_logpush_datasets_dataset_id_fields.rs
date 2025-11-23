// API module for path: /accounts/{account_id}/logpush/datasets/{dataset_id}/fields

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn get_accounts_account_id_logpush_datasets_dataset_id_fields(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/logpush/datasets/{dataset_id}/fields");
    client.get(&url).send().await?.json().await
}

