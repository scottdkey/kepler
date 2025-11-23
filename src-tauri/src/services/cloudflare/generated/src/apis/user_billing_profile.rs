// API module for path: /user/billing/profile

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn user_billing_profile_(_deprecated)_billing_profile_details(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/user/billing/profile");
    client.get(&url).send().await?.json().await
}

