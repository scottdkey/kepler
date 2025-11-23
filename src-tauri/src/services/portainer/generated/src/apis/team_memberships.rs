// API module for path: /team_memberships

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn TeamMembershipList(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/team_memberships");
    client.get(&url).send().await?.json().await
}

pub async fn TeamMembershipCreate(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/team_memberships");
    client.post(&url).send().await?.json().await
}

