use std::future::{Future, IntoFuture};
use std::marker::PhantomData;
use std::ops::Deref;
use std::pin::Pin;

use laravel::auth::Authenticatable;
use laravel::testing::{TestRequest, TestResponse};
use serde_json::{Map, Value, json};

use super::contract::{Wire, assert_contract};
use super::{FormData, IntoInput};
use crate::ModelColumn;
use crate::form::FormValue;
use crate::schema::FormStatePatch;

/// A change of a live field of a resource's form, which sends the form's state to the field's
/// `after_state_updated` as the browser does, and answers with what it changed:
///
/// ```ignore
/// app.halogen()
///     .form_state::<MeetupResource>(FormData::new().set(Meetup::title, "Rust Hanoi"))
///     .set(Meetup::venue_id, venue.id)
///     .acting_as(&organiser)
///     .await
///     .assert_set(Meetup::capacity, 120);
/// ```
///
/// It starts from the create page's state, which [`record`](Self::record) turns into the edit
/// page's. Awaiting it sends the request, which an error answers as any other, such as `403`:
/// [`FormStateResponse`] reaches the framework's `TestResponse` assertions too.
pub struct TestFormState<M> {
    pub(super) request: TestRequest,
    key: Option<String>,
    field: Option<&'static str>,
    state: Map<String, Value>,
    model: PhantomData<fn() -> M>,
}

impl<M> std::fmt::Debug for TestFormState<M> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("TestFormState")
            .field("key", &self.key)
            .field("field", &self.field)
            .finish_non_exhaustive()
    }
}

impl<M> TestFormState<M> {
    pub(super) fn new(request: TestRequest, input: FormData<M>) -> Self {
        Self {
            request,
            key: None,
            field: None,
            state: input.into_values(),
            model: PhantomData,
        }
    }

    /// Sends the state of the edit page of the record whose route key is `key`, which the policy
    /// must let the user update.
    pub fn record(mut self, key: impl std::fmt::Display) -> Self {
        self.key = Some(key.to_string());
        self
    }

    /// Changes the field of `column` to `value`, as the user does, which is the field whose
    /// `after_state_updated` runs: the last one changed, when called again.
    pub fn set<C>(mut self, column: C, value: impl IntoInput<<C::Value as FormValue>::Input>) -> Self
    where
        C: ModelColumn<M>,
        C::Value: FormValue,
    {
        let value = <C::Value as FormValue>::encode(value.into_input());
        self.state.insert(column.name().to_owned(), value);
        self.field = Some(column.name());
        self
    }

    /// Sends the request as `user`, as the framework's `TestRequest::acting_as` does.
    pub fn acting_as<U: Authenticatable>(mut self, user: &U) -> Self {
        self.request = self.request.acting_as(user);
        self
    }
}

impl<M: 'static> IntoFuture for TestFormState<M> {
    type Output = FormStateResponse<M>;
    type IntoFuture = Pin<Box<dyn Future<Output = FormStateResponse<M>> + Send>>;

    fn into_future(self) -> Self::IntoFuture {
        let Some(field) = self.field else {
            panic!("a form state request changes a live field: call `set` with its column");
        };
        let action = if self.key.is_some() { "update" } else { "create" };
        let request = self.request.json(json!({
            "action": action,
            "key": self.key,
            "field": field,
            "state": self.state,
        }));
        Box::pin(async move { FormStateResponse::new(request.await) })
    }
}

/// The answer to a [`TestFormState`] or a [`TestFormAction`](super::TestFormAction): what the
/// field's `after_state_updated` or the action changed in the form, typed by the model's columns. It
/// derefs to the framework's `TestResponse`.
pub struct FormStateResponse<M> {
    response: TestResponse,
    model: PhantomData<fn() -> M>,
}

impl<M> std::fmt::Debug for FormStateResponse<M> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("FormStateResponse").finish_non_exhaustive()
    }
}

impl<M> FormStateResponse<M> {
    pub(super) fn new(response: TestResponse) -> Self {
        Self {
            response,
            model: PhantomData,
        }
    }

    /// What the hook or the action changed in the form.
    ///
    /// # Panics
    ///
    /// When the request failed, such as with a `403`.
    #[track_caller]
    pub fn patch(&self) -> FormStatePatch {
        let status = self.response.status();
        assert!(
            status.is_success(),
            "expected the form's new state, but the request failed with {status}: {}",
            self.response.text()
        );
        let json = self.response.json();
        assert_contract(Wire::FormStatePatch, "the form's new state", &json);
        serde_json::from_value(json)
            .unwrap_or_else(|error| panic!("expected the form's new state, which doesn't parse: {error}"))
    }

    /// Asserts that the hook or the action set the field of `column` to `value`, of the type its field
    /// writes.
    #[track_caller]
    pub fn assert_set<C>(&self, column: C, value: impl IntoInput<<C::Value as FormValue>::Input>) -> &Self
    where
        C: ModelColumn<M>,
        C::Value: FormValue,
    {
        let expected = <C::Value as FormValue>::encode(value.into_input());
        let patch = self.patch();
        assert_eq!(
            patch.state.get(column.name()),
            Some(&expected),
            "expected `{}` to be set, but the form's changes are {:?}",
            column.name(),
            patch.state
        );
        self
    }

    /// Asserts that the hook or the action left the field of `column` as the user had it.
    #[track_caller]
    pub fn assert_not_set<C: ModelColumn<M>>(&self, column: C) -> &Self {
        let patch = self.patch();
        assert!(
            !patch.state.contains_key(column.name()),
            "expected `{}` to be left as it was, but the form's changes are {:?}",
            column.name(),
            patch.state
        );
        self
    }
}

impl<M> Deref for FormStateResponse<M> {
    type Target = TestResponse;

    fn deref(&self) -> &TestResponse {
        &self.response
    }
}
