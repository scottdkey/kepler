// API module for path: /stacks/{id}/git/redeploy

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn StackGitRedeploy(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/stacks/{id}/git/redeploy");
    client.put(&url).send().await?.json().await
}

