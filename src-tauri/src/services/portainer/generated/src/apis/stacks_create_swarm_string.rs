// API module for path: /stacks/create/swarm/string

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn StackCreateDockerSwarmString(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/stacks/create/swarm/string");
    client.post(&url).send().await?.json().await
}

