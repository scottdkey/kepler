// API module for path: /team_memberships/{id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn TeamMembershipUpdate(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/team_memberships/{id}");
    client.put(&url).send().await?.json().await
}

pub async fn TeamMembershipDelete(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/team_memberships/{id}");
    client.delete(&url).send().await?.json().await
}

