// API module for path: /kubernetes/{id}/clusterroles

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn GetAllKubernetesClusterRoles(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/kubernetes/{id}/clusterroles");
    client.get(&url).send().await?.json().await
}

