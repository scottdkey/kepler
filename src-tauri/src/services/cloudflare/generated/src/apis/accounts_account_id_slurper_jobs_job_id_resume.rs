// API module for path: /accounts/{account_id}/slurper/jobs/{job_id}/resume

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn slurper_resume_job(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/slurper/jobs/{job_id}/resume");
    client.put(&url).send().await?.json().await
}

