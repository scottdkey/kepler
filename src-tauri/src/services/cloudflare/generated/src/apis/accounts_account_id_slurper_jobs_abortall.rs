// API module for path: /accounts/{account_id}/slurper/jobs/abortAll

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn slurper_abort_all_jobs(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/slurper/jobs/abortAll");
    client.put(&url).send().await?.json().await
}

