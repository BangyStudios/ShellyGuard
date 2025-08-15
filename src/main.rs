use anyhow::{Context, Result};
use reqwest::Client;
use serde::{Deserialize, Serialize};
use std::time::Duration;
use tokio::time::sleep;

/// Device configuration
const BASE_URL: &str = "http://192.168.1.22";
const RPC_PATH: &str = "/rpc";    // POST http://192.168.1.22/rpc
const STATUS_URL: &str = "/rpc/Shelly.GetStatus";

/// Temperature thresholds (°C)
const OFF_ABOVE: f64 = 90.0;  // turn OFF when strictly above this
const ON_BELOW: f64 = 70.0;   // turn ON when strictly below this

/// Polling interval
const POLL_SECS: u64 = 10;

#[derive(Debug, Deserialize)]
struct Temperature {
    #[serde(rename = "tC")]
    t_c: f64,
}

#[derive(Debug, Deserialize)]
struct Switch {
    output: bool,
    temperature: Temperature,
}

#[derive(Debug, Deserialize)]
struct Status {
    // The JSON key includes a colon, so we rename it.
    #[serde(rename = "switch:0")]
    switch0: Switch,
}

#[derive(Debug, Serialize)]
struct RpcParams {
    id: u32,
    on: bool,
}

#[derive(Debug, Serialize)]
struct RpcPayload {
    id: u32,
    method: String,
    params: RpcParams,
}

#[tokio::main]
async fn main() -> Result<()> {
    let client = Client::builder()
        .timeout(Duration::from_secs(5))
        .build()
        .context("building HTTP client")?;

    loop {
        match tick(&client).await {
            Ok(()) => { /* all good */ }
            Err(e) => eprintln!("[WARN] {}", e),
        }
        sleep(Duration::from_secs(POLL_SECS)).await;
    }
}

async fn tick(client: &Client) -> Result<()> {
    let status = fetch_status(client).await?;
    let t = status.switch0.temperature.t_c;
    let current_output = status.switch0.output;

    // Determine if we need to change state
    let desired = if t > OFF_ABOVE {
        Some(false) // turn OFF
    } else if t < ON_BELOW {
        Some(true) // turn ON
    } else {
        None // within deadband; do nothing
    };

    if let Some(want_on) = desired {
        if want_on != current_output {
            send_switch_command(client, 0, want_on).await?;
            println!(
                "[ACTION] tC={:.1} → set output {}",
                t,
                if want_on { "ON" } else { "OFF" }
            );
        } else {
            println!(
                "[SKIP] tC={:.1}, desired matches current ({}).",
                t,
                if current_output { "ON" } else { "OFF" }
            );
        }
    } else {
        println!(
            "[IDLE] tC={:.1} within band ({}–{}). No action.",
            t, ON_BELOW, OFF_ABOVE
        );
    }

    Ok(())
}

async fn fetch_status(client: &Client) -> Result<Status> {
    let url = format!("{BASE_URL}{STATUS_URL}");
    let resp = client
        .get(&url)
        .send()
        .await
        .with_context(|| format!("GET {url}"))?
        .error_for_status()
        .with_context(|| format!("GET {url} returned error status"))?;

    let status: Status = resp.json().await.context("parsing status JSON")?;
    Ok(status)
}

async fn send_switch_command(client: &Client, id: u32, on: bool) -> Result<()> {
    let url = format!("{BASE_URL}{RPC_PATH}");
    let payload = RpcPayload {
        id: 0,
        method: "Switch.Set".to_string(),
        params: RpcParams { id, on },
    };

    let resp = client
        .post(&url)
        .json(&payload)
        .send()
        .await
        .with_context(|| format!("POST {url}"))?
        .error_for_status()
        .with_context(|| format!("POST {url} returned error status"))?;

    // Optionally inspect response JSON:
    // let v: serde_json::Value = resp.json().await?;
    // println!("RPC response: {v}");

    // If you don't need the body:
    let _ = resp.bytes().await; // drain body
    Ok(())
}