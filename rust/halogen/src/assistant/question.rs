// One question outside a conversation, as in a record's discussion: the same limits and provider, one step without
// tools, and its tokens on the user's day.

use std::time::Duration;

use laravel::http::StatusCode;
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit, TooManyAttempts};
use laravel::stream::StreamExt;
use laravel::task;
use serde_json::json;

use super::conversation::Assisted;
use super::provider::{Message, StepEvent, StepRequest, StepResponse, Usage};
use super::providers;
use super::run::{counted, wrote};
use crate::PanelUser;

/// A limit of the user's that a question is over: how long to wait, and the words that say so.
pub(crate) struct OverLimit {
    wait: Duration,
    message: String,
}

impl OverLimit {
    pub(crate) fn into_response(self) -> Response {
        (StatusCode::TOO_MANY_REQUESTS, Json(json!({ "message": self.message })))
            .with_header("retry-after", self.wait.as_secs().max(1).to_string())
    }
}

impl<U: PanelUser> Assisted<U> {
    /// Counts a question against the rate that the user's conversations share.
    pub(super) async fn attempt(&self) -> laravel::Result<Result<(), TooManyAttempts>> {
        let key = format!(
            "halogen.assistant|{}|messages|{}",
            self.panel.channel_path(),
            serde_json::to_string(&self.user.auth_id())?
        );
        Ok(
            rate_limit::attempt(&key, Limit::per_minute(self.assistant().rate_limit))
                .await?
                .map(|_| ()),
        )
    }

    /// The limit that keeps the user from one more question, which it counts.
    pub(crate) async fn count_question(&self) -> laravel::Result<Option<OverLimit>> {
        if let Err(too_many) = self.attempt().await? {
            return Ok(Some(OverLimit {
                wait: *too_many.retry_after(),
                message: self.panel.trans("errors.descriptions.too_many_requests", &[]),
            }));
        }
        self.over_budget().await
    }

    /// Until the next day of the panel's time zone, once the user's tokens of the day are spent.
    pub(crate) async fn over_budget(&self) -> laravel::Result<Option<OverLimit>> {
        let Some(budget) = self.assistant().daily_token_budget else {
            return Ok(None);
        };
        let (today, tomorrow) = super::budget_day(&self.panel.localization.timezone)?;
        let spent = self.store.spent_tokens(&self.user, &today.to_string()).await?;
        if spent < budget {
            return Ok(None);
        }
        let seconds = tomorrow.duration_since(laravel::now().timestamp()).as_secs();
        Ok(Some(OverLimit {
            wait: Duration::from_secs(u64::try_from(seconds).unwrap_or_default()),
            message: self.panel.trans("assistant.errors.budget", &[]),
        }))
    }

    /// The host's own instructions.
    pub(crate) fn instructions(&self) -> Option<&str> {
        self.assistant().instructions.as_deref()
    }

    /// The model's answer to `prompt` in one step without tools, `within` at most. The step's tokens count, cut or
    /// whole.
    pub(crate) async fn ask(
        &self,
        instructions: String,
        prompt: String,
        max_tokens: u32,
        within: Duration,
    ) -> laravel::Result<StepResponse> {
        let Some(provider) = self.assistant().provider_for(&self.user).await? else {
            return Err(laravel::abort(404));
        };
        let request = StepRequest {
            instructions: Some(instructions),
            messages: vec![Message::user(prompt)],
            max_tokens: Some(max_tokens),
            ..StepRequest::default()
        };
        // The bytes that the step wrote, from the provider's answer on, and its tokens so far.
        let mut written = None;
        let mut going = Usage::default();
        let step = async {
            let mut events = providers::stream_step(&provider, &request, &|_| {}).await?;
            written = Some(0_u64);
            while let Some(event) = events.next().await {
                let event = event?;
                written = written.map(|bytes| bytes.saturating_add(wrote(&event)));
                match event {
                    StepEvent::Usage(usage) => going = usage,
                    StepEvent::Finish(response) => return Ok(response),
                    StepEvent::TextDelta { .. } | StepEvent::ToolCall(_) => {}
                }
            }
            Err(laravel::Error::msg("the provider's answer ended early"))
        };
        let answered = match task::timeout(within, step).await {
            Ok(answered) => answered,
            Err(_) => Err(laravel::Error::msg("the provider's answer took too long")),
        };
        let spent = match (&answered, written) {
            (Ok(response), _) => response.usage,
            (Err(_), Some(written)) => counted(&request, written, going),
            (Err(_), None) => Usage::default(),
        };
        let tokens = super::run::tokens(spent);
        if tokens > 0 {
            self.store.spend(&self.user, tokens).await?;
        }
        answered
    }
}
