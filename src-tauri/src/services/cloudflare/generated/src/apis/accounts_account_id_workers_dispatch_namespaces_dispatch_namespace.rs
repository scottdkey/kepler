// API module for path: /accounts/{account_id}/workers/dispatch/namespaces/{dispatch_namespace}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn namespace_worker_get_namespace(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/workers/dispatch/namespaces/{dispatch_namespace}");
    client.get(&url).send().await?.json().await
}

pub async fn namespace_worker_put_namespace(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/workers/dispatch/namespaces/{dispatch_namespace}");
    client.put(&url).send().await?.json().await
}

pub async fn namespace_worker_delete_namespace(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/workers/dispatch/namespaces/{dispatch_namespace}");
    client.delete(&url).send().await?.json().await
}

pub async fn namespace_worker_patch_namespace(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/workers/dispatch/namespaces/{dispatch_namespace}");
    client.patch(&url).send().await?.json().await
}

