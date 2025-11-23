// API module for path: /accounts/{account_id}/workers/dispatch/namespaces/{dispatch_namespace}/scripts

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn namespace_worker_list_scripts(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/workers/dispatch/namespaces/{dispatch_namespace}/scripts");
    client.get(&url).send().await?.json().await
}

pub async fn namespace_worker_delete_scripts(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/workers/dispatch/namespaces/{dispatch_namespace}/scripts");
    client.delete(&url).send().await?.json().await
}

