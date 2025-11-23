// API module for path: /kubernetes/{id}/metrics/applications_resources

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn GetApplicationsResources(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/kubernetes/{id}/metrics/applications_resources");
    client.get(&url).send().await?.json().await
}

