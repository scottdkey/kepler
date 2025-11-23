// API module for path: /kubernetes/{id}/cluster_role_bindings/delete

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn DeleteClusterRoleBindings(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/kubernetes/{id}/cluster_role_bindings/delete");
    client.post(&url).send().await?.json().await
}

