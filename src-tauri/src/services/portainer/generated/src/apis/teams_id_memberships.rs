// API module for path: /teams/{id}/memberships

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn TeamMemberships(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/teams/{id}/memberships");
    client.get(&url).send().await?.json().await
}

