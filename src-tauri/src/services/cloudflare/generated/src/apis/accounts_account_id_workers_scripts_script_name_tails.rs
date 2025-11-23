// API module for path: /accounts/{account_id}/workers/scripts/{script_name}/tails

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn get_accounts_account_id_workers_scripts_script_name_tails(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/workers/scripts/{script_name}/tails");
    client.get(&url).send().await?.json().await
}

pub async fn worker_tail_logs_start_tail(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/workers/scripts/{script_name}/tails");
    client.post(&url).send().await?.json().await
}

