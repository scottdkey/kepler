// API module for path: /gitops/repo/file/preview

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn GitOperationRepoFilePreview(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/gitops/repo/file/preview");
    client.post(&url).send().await?.json().await
}

