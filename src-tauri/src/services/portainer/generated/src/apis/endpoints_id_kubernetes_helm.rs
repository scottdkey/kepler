// API module for path: /endpoints/{id}/kubernetes/helm

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn HelmList(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/endpoints/{id}/kubernetes/helm");
    client.get(&url).send().await?.json().await
}

pub async fn HelmInstall(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/endpoints/{id}/kubernetes/helm");
    client.post(&url).send().await?.json().await
}

