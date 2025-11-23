// API module for path: /accounts/{account_id}/event_notifications/r2/{bucket_name}/configuration/queues/{queue_id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn r2_get_event_notification_config(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/event_notifications/r2/{bucket_name}/configuration/queues/{queue_id}");
    client.get(&url).send().await?.json().await
}

pub async fn r2_put_event_notification_config(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/event_notifications/r2/{bucket_name}/configuration/queues/{queue_id}");
    client.put(&url).send().await?.json().await
}

pub async fn r2_event_notification_delete_config(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/event_notifications/r2/{bucket_name}/configuration/queues/{queue_id}");
    client.delete(&url).send().await?.json().await
}

