// API module for path: /kubernetes/{id}/ingresses/count

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn GetAllKubernetesClusterIngressesCount(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/kubernetes/{id}/ingresses/count");
    client.get(&url).send().await?.json().await
}

