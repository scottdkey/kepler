// API module for path: /kubernetes/{id}/cron_jobs

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn GetKubernetesCronJobs(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/kubernetes/{id}/cron_jobs");
    client.get(&url).send().await?.json().await
}

