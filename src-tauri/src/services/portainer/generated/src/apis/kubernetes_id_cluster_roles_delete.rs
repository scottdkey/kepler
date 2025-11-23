// API module for path: /kubernetes/{id}/cluster_roles/delete

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn DeleteClusterRoles(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/kubernetes/{id}/cluster_roles/delete");
    client.post(&url).send().await?.json().await
}

