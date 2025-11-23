// API module for path: /users/{id}/helm/repositories/{repositoryID}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn HelmUserRepositoryDelete(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/users/{id}/helm/repositories/{repositoryID}");
    client.delete(&url).send().await?.json().await
}

