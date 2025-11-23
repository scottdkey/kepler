// API module for path: /kubernetes/{id}/clusterrolebindings

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn GetAllKubernetesClusterRoleBindings(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/kubernetes/{id}/clusterrolebindings");
    client.get(&url).send().await?.json().await
}

