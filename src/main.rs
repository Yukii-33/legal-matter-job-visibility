use reqwest::{Client, Method, StatusCode};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{env, fmt, time::Duration};

const BASE_URL: &str = "https://api.infrai.cc";

#[derive(Debug, Deserialize)]
struct Envelope {
    ok: bool,
    data: Option<Value>,
    error: Option<Value>,
}

#[derive(Debug)]
struct InfraiError(String);
impl fmt::Display for InfraiError { fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { f.write_str(&self.0) } }
impl std::error::Error for InfraiError {}

#[derive(Clone)]
struct Infrai { http: Client, key: String }

impl Infrai {
    fn from_env() -> Result<Self, InfraiError> {
        let key = env::var("INFRAI_API_KEY").map_err(|_| InfraiError("INFRAI_API_KEY is required".into()))?;
        Ok(Self { http: Client::new(), key })
    }

    async fn call(&self, method: Method, path: &str, body: Option<Value>) -> Result<Value, InfraiError> {
        let mut delay = Duration::from_millis(250);
        for attempt in 0..4 {
            let mut req = self.http.request(method.clone(), format!("{BASE_URL}{path}"))
                .header("Authorization", format!("Bearer {}", self.key));
            if let Some(ref value) = body { req = req.json(value); }
            let response = req.send().await.map_err(|e| InfraiError(e.to_string()))?;
            let status = response.status();
            let retry_after = response.headers().get("Retry-After").and_then(|v| v.to_str().ok()).and_then(|v| v.parse::<u64>().ok());
            let envelope: Envelope = response.json().await.map_err(|e| InfraiError(e.to_string()))?;
            if status == StatusCode::TOO_MANY_REQUESTS && attempt < 3 {
                tokio::time::sleep(Duration::from_secs(retry_after.unwrap_or(delay.as_secs().max(1)))).await;
                delay *= 2;
                continue;
            }
            if !envelope.ok { return Err(InfraiError(envelope.error.unwrap_or_else(|| json!({"message":"request rejected"})).to_string())); }
            return Ok(envelope.data.unwrap_or(Value::Null));
        }
        Err(InfraiError("request retry budget exhausted".into()))
    }

    async fn create_cron(&self, cron_expr: &str, task: &str) -> Result<Value, InfraiError> {
        self.call(Method::POST, "/v1/cron/create", Some(json!({"cron_expr": cron_expr, "task": task}))).await
    }
    async fn publish(&self, queue: &str, payload: Value) -> Result<Value, InfraiError> { self.call(Method::POST, "/v1/queue/publish", Some(json!({"queue": queue, "payload": payload}))).await }
    async fn consume(&self, queue: &str) -> Result<Value, InfraiError> { self.call(Method::POST, "/v1/queue/consume", Some(json!({"queue": queue, "max_messages": 1, "visibility_timeout": 60}))).await }
    async fn ack(&self, queue: &str, message_id: Value) -> Result<Value, InfraiError> { self.call(Method::POST, "/v1/queue/ack", Some(json!({"queue": queue, "message_id": message_id}))).await }
    async fn list_dead_letters(&self, queue: &str) -> Result<Value, InfraiError> { self.call(Method::GET, &format!("/v1/queue/dlq/list/{queue}"), None).await }
    async fn capture(&self, exception: Value) -> Result<Value, InfraiError> { self.call(Method::POST, "/v1/errors/capture", Some(exception)).await }
    async fn error_groups(&self) -> Result<Value, InfraiError> { self.call(Method::GET, "/v1/errors/groups", None).await }
}

#[derive(Debug, Serialize, Deserialize, PartialEq)]
struct MatterIntake { matter_id: String, signed_document_url: String, deadline_days: u32 }

fn follow_up_due(intake: &MatterIntake, elapsed_days: u32) -> bool { elapsed_days >= intake.deadline_days }

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let task = env::var("INFRAI_CRON_TASK")
        .ok().filter(|value| !value.trim().is_empty())
        .ok_or_else(|| InfraiError("INFRAI_CRON_TASK is required (callback URL)".into()))?;
    let queue = env::var("INFRAI_QUEUE")
        .ok().filter(|value| !value.trim().is_empty())
        .ok_or_else(|| InfraiError("INFRAI_QUEUE is required (isolated demo queue)".into()))?;
    let api = Infrai::from_env()?;
    let intake = MatterIntake { matter_id: "MAT-1042".into(), signed_document_url: "https://client.example/signed/MAT-1042".into(), deadline_days: 7 };
    let cron = api.create_cron("0 9 * * *", &task).await?;
    let _published = api.publish(&queue, json!({"matter_id": intake.matter_id.clone(), "signed_document_url": intake.signed_document_url.clone(), "deadline_days": intake.deadline_days})).await?;
    let consumed = api.consume(&queue).await?;
    if let Some(messages) = consumed.get("items").and_then(Value::as_array) {
        for message in messages {
            if let Some(message_id) = message.get("message_id").cloned() {
                api.ack(&queue, message_id).await?;
            }
        }
    }
    let due = follow_up_due(&intake, 7);
    println!("matter {}: follow-up due={due}; cron={cron}", intake.matter_id);
    let _ = api.list_dead_letters(&queue).await?;
    let _ = api.error_groups().await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn deadline_follow_up_is_due_on_boundary() {
        let intake = MatterIntake { matter_id: "M".into(), signed_document_url: "u".into(), deadline_days: 7 };
        assert!(follow_up_due(&intake, 7));
        assert!(!follow_up_due(&intake, 6));
    }
}
