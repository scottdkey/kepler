// API module for path: /user/tokens/permission_groups

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn permission_groups_list_permission_groups(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/user/tokens/permission_groups");
    client.get(&url).send().await?.json().await
}

