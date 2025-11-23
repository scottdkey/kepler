// API module for path: /zones/{zone_id}/logpush/jobs/{job_id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn get_zones_zone_id_logpush_jobs_job_id(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/logpush/jobs/{job_id}");
    client.get(&url).send().await?.json().await
}

pub async fn put_zones_zone_id_logpush_jobs_job_id(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/logpush/jobs/{job_id}");
    client.put(&url).send().await?.json().await
}

pub async fn delete_zones_zone_id_logpush_jobs_job_id(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/logpush/jobs/{job_id}");
    client.delete(&url).send().await?.json().await
}

