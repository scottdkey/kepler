// API module for path: /accounts/{account_id}/logs/control/cmb/config

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn get_accounts_account_id_logs_control_cmb_config(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/logs/control/cmb/config");
    client.get(&url).send().await?.json().await
}

pub async fn post_accounts_account_id_logs_control_cmb_config(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/logs/control/cmb/config");
    client.post(&url).send().await?.json().await
}

pub async fn delete_accounts_account_id_logs_control_cmb_config(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/logs/control/cmb/config");
    client.delete(&url).send().await?.json().await
}

