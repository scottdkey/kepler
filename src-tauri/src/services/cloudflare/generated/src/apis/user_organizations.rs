// API module for path: /user/organizations

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn user'_s_organizations_list_organizations(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/user/organizations");
    client.get(&url).send().await?.json().await
}

