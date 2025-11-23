// API module for path: /accounts/{account_id}/ai/run/@cf/defog/sqlcoder-7b-2

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn workers_ai_post_run_cf_defog_sqlcoder_7b_2(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/ai/run/@cf/defog/sqlcoder-7b-2");
    client.post(&url).send().await?.json().await
}

