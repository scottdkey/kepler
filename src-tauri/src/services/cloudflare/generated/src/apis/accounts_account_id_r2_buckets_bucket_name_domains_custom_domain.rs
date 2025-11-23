// API module for path: /accounts/{account_id}/r2/buckets/{bucket_name}/domains/custom/{domain}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn r2_get_custom_domain_settings(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/r2/buckets/{bucket_name}/domains/custom/{domain}");
    client.get(&url).send().await?.json().await
}

pub async fn r2_edit_custom_domain_settings(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/r2/buckets/{bucket_name}/domains/custom/{domain}");
    client.put(&url).send().await?.json().await
}

pub async fn r2_delete_custom_domain(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/r2/buckets/{bucket_name}/domains/custom/{domain}");
    client.delete(&url).send().await?.json().await
}

