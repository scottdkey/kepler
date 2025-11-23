// API module for path: /radar/leaked_credential_checks/timeseries_groups/compromised

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn radar_get_leaked_credential_checks_timeseries_group_by_compromised(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/radar/leaked_credential_checks/timeseries_groups/compromised");
    client.get(&url).send().await?.json().await
}

