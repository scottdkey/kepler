// API module for path: /accounts/{account_id}/event_notifications/r2/{bucket_name}/configuration

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn r2_get_event_notification_configs(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/event_notifications/r2/{bucket_name}/configuration");
    client.get(&url).send().await?.json().await
}

