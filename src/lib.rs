//! Mention Me referral API client for Laravel for Rust: referrer offers, referrals, share
//! links, rewards and referees.

use std::fmt;

use laravel::config::{Config, Env};
use laravel::container::Registrar;
use laravel::foundation::ServiceProvider;
use laravel::http::client::{self, PendingRequest};
use serde_json::{Map, Value, json};

/// Package config, read from `MENTIONME_*` env vars.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MentionMeConfig {
    /// `MENTIONME_API_KEY` (bearer token).
    pub api_key: String,
    /// `MENTIONME_BASE_URL`, default `https://api.mention-me.com/api/v2`.
    pub base_url: String,
}

impl Default for MentionMeConfig {
    fn default() -> Self {
        Self {
            api_key: String::new(),
            base_url: "https://api.mention-me.com/api/v2".into(),
        }
    }
}

/// A failed call: a non-2xx answer or a transport failure.
#[derive(Debug)]
pub enum MentionMeError {
    Api { status: u16, message: String },
    Http(client::Error),
}

impl fmt::Display for MentionMeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Api { status, message } => {
                write!(f, "Mention Me API error ({status}): {message}")
            }
            Self::Http(error) => write!(f, "Mention Me request failed: {error}"),
        }
    }
}

impl std::error::Error for MentionMeError {}

pub type Result<T> = std::result::Result<T, MentionMeError>;

/// Mention Me client.
#[derive(Debug, Clone, Default)]
pub struct MentionMe {
    config: MentionMeConfig,
}

#[allow(clippy::missing_errors_doc)]
impl MentionMe {
    #[must_use]
    pub fn new(config: MentionMeConfig) -> Self {
        Self { config }
    }

    fn http(&self) -> PendingRequest {
        PendingRequest::new()
            .base_url(self.config.base_url.trim_end_matches('/'))
            .token(&self.config.api_key)
            .accept_json()
    }

    async fn send(request: PendingRequest) -> Result<Value> {
        let response = request.send().await.map_err(MentionMeError::Http)?;
        let body: Value = response.json().unwrap_or(Value::Null);
        if response.failed() {
            let fallback = response.text();
            return Err(MentionMeError::Api {
                status: response.status().as_u16(),
                message: body["message"]
                    .as_str()
                    .map_or_else(|| fallback.into_owned(), str::to_owned),
            });
        }
        Ok(if body.is_null() { json!({}) } else { body })
    }

    pub async fn get(&self, uri: &str) -> Result<Value> {
        Self::send(self.http().get(uri)).await
    }

    pub async fn post(&self, uri: &str, body: Value) -> Result<Value> {
        Self::send(self.http().post(uri).json(body)).await
    }

    pub async fn create_referrer_offer(&self, data: Value) -> Result<Value> {
        self.post("/referrer-offer", data).await
    }

    pub async fn get_referral(&self, id: &str) -> Result<Value> {
        self.get(&format!("/referral/{id}")).await
    }

    pub async fn list_referrals(&self, customer_id: &str) -> Result<Value> {
        self.get(&format!("/referrer/{customer_id}/referrals"))
            .await
    }

    pub async fn get_share_links(&self, customer_id: &str) -> Result<Value> {
        self.get(&format!("/referrer/{customer_id}/share-links"))
            .await
    }

    pub async fn get_rewards(&self, customer_id: &str) -> Result<Value> {
        self.get(&format!("/referrer/{customer_id}/rewards")).await
    }

    pub async fn redeem_reward(
        &self,
        customer_id: &str,
        reward_id: Option<&str>,
        order_number: Option<&str>,
    ) -> Result<Value> {
        let mut body = Map::new();
        if let Some(reward) = reward_id {
            body.insert("reward_id".into(), json!(reward));
        }
        if let Some(order) = order_number {
            body.insert("order_number".into(), json!(order));
        }
        self.post(
            &format!("/referrer/{customer_id}/rewards/redeem"),
            Value::Object(body),
        )
        .await
    }

    pub async fn create_referee(&self, data: Value) -> Result<Value> {
        self.post("/referee", data).await
    }
}

/// Reads `MENTIONME_*` env vars and registers a shared [`MentionMe`] client.
pub struct MentionMeServiceProvider;

impl ServiceProvider for MentionMeServiceProvider {
    fn config(&self, config: &mut Config, env: &Env) {
        config.set(MentionMeConfig {
            api_key: env.get("MENTIONME_API_KEY").unwrap_or_default(),
            base_url: env
                .get("MENTIONME_BASE_URL")
                .unwrap_or_else(|| MentionMeConfig::default().base_url),
        });
    }

    fn register(&self, app: &mut Registrar) {
        let config = app.config().section::<MentionMeConfig>().clone();
        app.instance(MentionMe::new(config));
    }
}
