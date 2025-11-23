// API module for path: /users/{id}/helm/repositories

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn HelmUserRepositoriesList(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/users/{id}/helm/repositories");
    client.get(&url).send().await?.json().await
}

pub async fn HelmUserRepositoryCreate(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/users/{id}/helm/repositories");
    client.post(&url).send().await?.json().await
}

