// API module for path: /kubernetes/{id}/cron_jobs/delete

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn DeleteCronJobs(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/kubernetes/{id}/cron_jobs/delete");
    client.post(&url).send().await?.json().await
}

