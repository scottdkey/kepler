// API module for path: /accounts/{account_id}/slurper/jobs

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn slurper_list_jobs(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/slurper/jobs");
    client.get(&url).send().await?.json().await
}

pub async fn slurper_create_job(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/slurper/jobs");
    client.post(&url).send().await?.json().await
}

