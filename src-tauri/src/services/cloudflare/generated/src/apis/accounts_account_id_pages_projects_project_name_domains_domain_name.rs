// API module for path: /accounts/{account_id}/pages/projects/{project_name}/domains/{domain_name}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn pages_domains_get_domain(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/pages/projects/{project_name}/domains/{domain_name}");
    client.get(&url).send().await?.json().await
}

pub async fn pages_domains_delete_domain(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/pages/projects/{project_name}/domains/{domain_name}");
    client.delete(&url).send().await?.json().await
}

pub async fn pages_domains_patch_domain(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/pages/projects/{project_name}/domains/{domain_name}");
    client.patch(&url).send().await?.json().await
}

