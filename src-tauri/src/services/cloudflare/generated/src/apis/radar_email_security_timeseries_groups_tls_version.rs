// API module for path: /radar/email/security/timeseries_groups/tls_version

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn radar_get_email_security_timeseries_group_by_tls_version(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/radar/email/security/timeseries_groups/tls_version");
    client.get(&url).send().await?.json().await
}

