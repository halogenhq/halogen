use std::future::{Future, IntoFuture};
use std::marker::PhantomData;
use std::pin::Pin;

use laravel::auth::Authenticatable;
use laravel::testing::TestRequest;
use serde_json::{Map, Value, json};

use super::{FormData, FormStateResponse, PassesMultiFactorChallenges};

/// A run of a form action, which sends the form's state to the action as the browser does, and
/// answers with what it changed:
///
/// ```ignore
/// app.halogen()
///     .call_form_action::<StaffResource, RegenerateApiToken>(FormData::new())
///     .record(member.id)
///     .acting_as(&admin)
///     .await
///     .assert_ok();
/// ```
///
/// It runs on the create page's form, or a schema page's, which [`record`](Self::record) turns into
/// the edit page's of a record. Awaiting it sends the request, which an error answers as any other,
/// such as `403`. Its [`FormStateResponse`] reads what the action set in the form, and the
/// framework's `TestResponse` assertions read its toast, as
/// `assert_json_path("notification.status", "warning")`.
pub struct TestFormAction<M> {
    request: TestRequest,
    key: Option<String>,
    state: Map<String, Value>,
    input: Map<String, Value>,
    model: PhantomData<fn() -> M>,
}

impl<M> std::fmt::Debug for TestFormAction<M> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("TestFormAction")
            .field("key", &self.key)
            .finish_non_exhaustive()
    }
}

impl<M> TestFormAction<M> {
    pub(super) fn new(request: TestRequest, input: FormData<M>) -> Self {
        Self {
            request,
            key: None,
            state: input.into_values(),
            input: Map::new(),
            model: PhantomData,
        }
    }

    /// Fills in the action's modal, whose input is `I`:
    /// `input(FormData::new().set(PasteAgendaInput::lines, "19:00 Doors open"))`.
    pub fn input<I>(mut self, input: FormData<I>) -> Self {
        self.input = input.into_values();
        self
    }

    /// Runs the action on the edit page of the record whose route key is `key`, which the policy
    /// must let the user update.
    pub fn record(mut self, key: impl std::fmt::Display) -> Self {
        self.key = Some(key.to_string());
        self
    }

    /// Sends the request as `user`, as the framework's `TestRequest::acting_as` does.
    pub fn acting_as<U: Authenticatable>(mut self, user: &U) -> Self {
        self.request = self.request.acting_as(user);
        self
    }

    /// Sends the request as `user`, past their multi-factor challenge, as
    /// [`PassesMultiFactorChallenges::acting_as_past_challenge`] does.
    pub fn acting_as_past_challenge<U: Authenticatable>(mut self, user: &U) -> Self {
        self.request = self.request.acting_as_past_challenge(user);
        self
    }
}

impl<M: 'static> IntoFuture for TestFormAction<M> {
    type Output = FormStateResponse<M>;
    type IntoFuture = Pin<Box<dyn Future<Output = FormStateResponse<M>> + Send>>;

    fn into_future(self) -> Self::IntoFuture {
        let action = if self.key.is_some() { "update" } else { "create" };
        let request = self.request.json(json!({
            "action": action,
            "key": self.key,
            "state": self.state,
            "input": self.input,
        }));
        Box::pin(async move { FormStateResponse::new(request.await) })
    }
}
