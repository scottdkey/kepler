// API module for path: /accounts/{account_id}/logpush/jobs/{job_id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn get_accounts_account_id_logpush_jobs_job_id(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/logpush/jobs/{job_id}");
    client.get(&url).send().await?.json().await
}

pub async fn put_accounts_account_id_logpush_jobs_job_id(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/logpush/jobs/{job_id}");
    client.put(&url).send().await?.json().await
}

pub async fn delete_accounts_account_id_logpush_jobs_job_id(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/logpush/jobs/{job_id}");
    client.delete(&url).send().await?.json().await
}

