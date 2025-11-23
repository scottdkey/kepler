// API module for path: /endpoints/{id}/edge/jobs/{jobID}/logs

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn post_endpoints_id_edge_jobs_jobid_logs(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/endpoints/{id}/edge/jobs/{jobID}/logs");
    client.post(&url).send().await?.json().await
}

