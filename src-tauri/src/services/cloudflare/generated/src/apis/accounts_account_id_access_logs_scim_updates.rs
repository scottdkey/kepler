// API module for path: /accounts/{account_id}/access/logs/scim/updates

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn access_scim_update_logs_list_access_scim_update_logs(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/access/logs/scim/updates");
    client.get(&url).send().await?.json().await
}

