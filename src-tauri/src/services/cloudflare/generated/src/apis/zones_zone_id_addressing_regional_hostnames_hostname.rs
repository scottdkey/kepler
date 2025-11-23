// API module for path: /zones/{zone_id}/addressing/regional_hostnames/{hostname}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn dls_account_regional_hostnames_account_fetch_hostname(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/addressing/regional_hostnames/{hostname}");
    client.get(&url).send().await?.json().await
}

pub async fn dls_account_regional_hostnames_account_delete_hostname(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/addressing/regional_hostnames/{hostname}");
    client.delete(&url).send().await?.json().await
}

pub async fn dls_account_regional_hostnames_account_patch_hostname(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/addressing/regional_hostnames/{hostname}");
    client.patch(&url).send().await?.json().await
}

