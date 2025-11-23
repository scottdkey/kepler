// API module for path: /accounts/{account_id}/ai/run/@cf/deepseek-ai/deepseek-math-7b-instruct

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn workers_ai_post_run_cf_deepseek_ai_deepseek_math_7b_instruct(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/ai/run/@cf/deepseek-ai/deepseek-math-7b-instruct");
    client.post(&url).send().await?.json().await
}

