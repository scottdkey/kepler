// API module for path: /user/invites/{invite_id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn user'_s_invites_invitation_details(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/user/invites/{invite_id}");
    client.get(&url).send().await?.json().await
}

pub async fn user'_s_invites_respond_to_invitation(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/user/invites/{invite_id}");
    client.patch(&url).send().await?.json().await
}

