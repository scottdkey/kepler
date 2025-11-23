// API module for path: /accounts/{account_id}/ai-gateway/evaluation-types

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn aig_config_list_evaluators(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/ai-gateway/evaluation-types");
    client.get(&url).send().await?.json().await
}

