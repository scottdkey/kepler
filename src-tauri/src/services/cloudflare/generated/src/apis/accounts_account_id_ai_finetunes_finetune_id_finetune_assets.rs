// API module for path: /accounts/{account_id}/ai/finetunes/{finetune_id}/finetune-assets

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn workers_ai_upload_finetune_asset(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/ai/finetunes/{finetune_id}/finetune-assets");
    client.post(&url).send().await?.json().await
}

