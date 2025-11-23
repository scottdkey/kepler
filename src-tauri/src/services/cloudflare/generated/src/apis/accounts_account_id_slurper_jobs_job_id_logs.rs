// API module for path: /accounts/{account_id}/slurper/jobs/{job_id}/logs

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn slurper_get_job_logs(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/slurper/jobs/{job_id}/logs");
    client.get(&url).send().await?.json().await
}

