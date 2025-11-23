// API module for path: /accounts/{account_id}/workers/dispatch/namespaces/{dispatch_namespace}/scripts/{script_name}/assets-upload-session

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn namespace_worker_script_update_create_assets_upload_session(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/workers/dispatch/namespaces/{dispatch_namespace}/scripts/{script_name}/assets-upload-session");
    client.post(&url).send().await?.json().await
}

