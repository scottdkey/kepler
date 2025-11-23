// API module for path: /users/{id}/memberships

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn UserMembershipsInspect(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/users/{id}/memberships");
    client.get(&url).send().await?.json().await
}

