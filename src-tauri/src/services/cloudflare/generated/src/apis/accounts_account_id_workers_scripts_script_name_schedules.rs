// API module for path: /accounts/{account_id}/workers/scripts/{script_name}/schedules

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn worker_cron_trigger_get_cron_triggers(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/workers/scripts/{script_name}/schedules");
    client.get(&url).send().await?.json().await
}

pub async fn worker_cron_trigger_update_cron_triggers(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/workers/scripts/{script_name}/schedules");
    client.put(&url).send().await?.json().await
}

