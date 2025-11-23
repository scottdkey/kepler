// API module for path: /user/invites

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn user'_s_invites_list_invitations(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/user/invites");
    client.get(&url).send().await?.json().await
}

