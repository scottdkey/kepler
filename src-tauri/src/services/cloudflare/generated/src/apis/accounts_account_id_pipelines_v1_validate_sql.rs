// API module for path: /accounts/{account_id}/pipelines/v1/validate_sql

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn postV4AccountsByAccount_idPipelinesV1Validate_sql(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/pipelines/v1/validate_sql");
    client.post(&url).send().await?.json().await
}

