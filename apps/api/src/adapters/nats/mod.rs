use async_trait::async_trait;

use crate::error::AppError;
use crate::ports::EventBroker;

pub struct NatsEventBroker {
    client: async_nats::Client,
}

impl NatsEventBroker {
    pub async fn connect(url: &str) -> Result<Self, AppError> {
        let client = async_nats::connect(url)
            .await
            .map_err(|e| AppError::Internal(format!("nats connect failed: {e}")))?;
        Ok(Self { client })
    }

    /// Raw client for adapter-level subscriptions (e.g. the SSE live stream).
    pub fn client(&self) -> async_nats::Client {
        self.client.clone()
    }
}

#[async_trait]
impl EventBroker for NatsEventBroker {
    async fn publish(&self, subject: &str, payload: &[u8]) -> Result<(), AppError> {
        self.client
            .publish(subject.to_string(), payload.to_vec().into())
            .await
            .map_err(|e| AppError::Internal(format!("nats publish failed: {e}")))
    }

    async fn health_check(&self) -> Result<(), AppError> {
        self.client
            .flush()
            .await
            .map_err(|e| AppError::Internal(format!("nats health failed: {e}")))
    }
}
