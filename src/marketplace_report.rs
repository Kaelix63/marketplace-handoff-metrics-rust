use reqwest::{Client, StatusCode};
use serde::Serialize;
use serde_json::{json, Value};
use thiserror::Error;
use tokio::time::{sleep, Duration};

#[derive(Debug, Error)]
pub enum MetricsError {
    #[error("INFRAI_API_KEY is not set")]
    MissingKey,
    #[error("transport error: {0}")]
    Transport(#[from] reqwest::Error),
    #[error("Infrai rejected the request ({status}): {message}")]
    Api { status: u16, message: String },
    #[error("invalid response envelope: {0}")]
    Envelope(String),
}

#[derive(Clone)]
pub struct InfraiClient {
    http: Client,
    key: String,
    base_url: String,
}

#[derive(Debug, Serialize)]
pub struct MetricPoint<'a> {
    #[serde(rename = "type")]
    pub kind: &'a str,
    pub name: &'a str,
    pub value: f64,
    pub tags: Value,
}

impl InfraiClient {
    pub fn from_env() -> Result<Self, MetricsError> {
        let key = std::env::var("INFRAI_API_KEY").map_err(|_| MetricsError::MissingKey)?;
        Ok(Self { http: Client::new(), key, base_url: "https://api.infrai.cc".to_owned() })
    }

    async fn call(&self, method: reqwest::Method, path: &str, body: Option<Value>) -> Result<Value, MetricsError> {
        let mut attempt = 0u32;
        loop {
            let mut request = self.http.request(method.clone(), format!("{}{}", self.base_url, path))
                .header("Authorization", format!("Bearer {}", self.key));
            if let Some(payload) = &body { request = request.json(payload); }
            let response = request.send().await?;
            let status = response.status();
            let envelope: Value = response.json().await?;
            if envelope.get("ok").and_then(Value::as_bool) != Some(true) {
                let message = envelope.get("error").cloned().unwrap_or(Value::Null).to_string();
                return Err(MetricsError::Api { status: status.as_u16(), message });
            }
            if status == StatusCode::TOO_MANY_REQUESTS && attempt < 4 {
                let wait = 2u64.pow(attempt);
                attempt += 1;
                sleep(Duration::from_secs(wait)).await;
                continue;
            }
            return Ok(envelope.get("data").cloned().unwrap_or(Value::Null));
        }
    }

    pub async fn report(&self, point: &MetricPoint<'_>) -> Result<Value, MetricsError> {
        // The call site maps directly to the documented metrics.report operation.
        self.call(reqwest::Method::POST, "/v1/metrics/report", Some(serde_json::to_value(point).map_err(|e| MetricsError::Envelope(e.to_string()))?)).await
    }

    pub async fn usage_timeseries(&self) -> Result<Value, MetricsError> {
        self.call(reqwest::Method::GET, "/v1/account/usage/timeseries", None).await
    }
}

pub fn handoff_metric(seller: &str, buyer_update: &str, handed_off: bool) -> MetricPoint<'static> {
    let _ = (seller, buyer_update);
    MetricPoint { kind: "counter", name: "marketplace.order_handoff", value: if handed_off { 1.0 } else { 0.0 }, tags: json!({ "workflow": "seller-buyer-order" }) }
}

#[cfg(test)]
mod tests {
    use super::handoff_metric;

    #[test]
    fn only_handed_off_orders_count() {
        let accepted = handoff_metric("seller-7", "address-confirmed", true);
        let pending = handoff_metric("seller-7", "address-confirmed", false);
        assert_eq!(accepted.value, 1.0);
        assert_eq!(pending.value, 0.0);
        assert_eq!(accepted.name, "marketplace.order_handoff");
    }
}
