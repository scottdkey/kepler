// API module for path: /radar/ai/bots/timeseries_groups/user_agent

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn radar_get_ai_bots_timeseries_group_by_user_agent(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/radar/ai/bots/timeseries_groups/user_agent");
    client.get(&url).send().await?.json().await
}

