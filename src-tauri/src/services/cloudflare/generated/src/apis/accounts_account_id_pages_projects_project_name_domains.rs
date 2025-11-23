// API module for path: /accounts/{account_id}/pages/projects/{project_name}/domains

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn pages_domains_get_domains(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/pages/projects/{project_name}/domains");
    client.get(&url).send().await?.json().await
}

pub async fn pages_domains_add_domain(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/pages/projects/{project_name}/domains");
    client.post(&url).send().await?.json().await
}

