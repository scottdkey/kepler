// API module for path: /user/organizations/{organization_id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn user'_s_organizations_organization_details(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/user/organizations/{organization_id}");
    client.get(&url).send().await?.json().await
}

pub async fn user'_s_organizations_leave_organization(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/user/organizations/{organization_id}");
    client.delete(&url).send().await?.json().await
}

