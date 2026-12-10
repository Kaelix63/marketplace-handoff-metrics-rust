mod marketplace_report;

use marketplace_report::{handoff_metric, InfraiClient};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = InfraiClient::from_env()?;
    let point = handoff_metric("seller-7", "address-confirmed", true);
    let reported = client.report(&point).await?;
    let usage = client.usage_timeseries().await?;
    println!("reported order handoff: {reported}");
    println!("account usage for the same key: {usage}");
    Ok(())
}

