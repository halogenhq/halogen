use std::future::{Future, IntoFuture};
use std::marker::PhantomData;
use std::ops::Deref;
use std::pin::Pin;

use laravel::auth::Authenticatable;
use laravel::testing::{TestRequest, TestResponse};
use serde_json::{Map, Value, json};

use super::contract::{Wire, assert_contract};
use super::{FormData, IntoInput, PassesMultiFactorChallenges};
use crate::form::{Block, BlockList, FormValue, ItemList, relation_name};
use crate::schema::FormStatePatch;
use crate::{HasRelation, ModelColumn};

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
/// page's. A schema page's form ([`TestPanel::page_form_state`](super::TestPanel::page_form_state)) and an action's
/// modal ([`TestPanel::action_form_state`](super::TestPanel::action_form_state)) have no record to edit.
/// A field in a list's items is changed by its path, with [`set_item`](Self::set_item) in a
/// repeater's and [`set_block_item`](Self::set_block_item) in a builder's. Awaiting it sends the
/// request, which an error answers as any other, such as `403`: [`FormStateResponse`] reaches the
/// framework's `TestResponse` assertions too.
pub struct TestFormState<M> {
    request: TestRequest,
    target: Target,
    key: Option<String>,
    field: Option<String>,
    state: Map<String, Value>,
    model: PhantomData<fn() -> M>,
}

#[derive(Debug, Clone, Copy)]
pub(super) enum Target {
    Record,
    NoRecord,
}

impl<M> std::fmt::Debug for TestFormState<M> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("TestFormState")
            .field("target", &self.target)
            .field("key", &self.key)
            .field("field", &self.field)
            .finish_non_exhaustive()
    }
}

impl<M> TestFormState<M> {
    pub(super) fn new(request: TestRequest, input: FormData<M>, target: Target) -> Self {
        Self {
            request,
            target,
            key: None,
            field: None,
            state: input.into_values(),
            model: PhantomData,
        }
    }

    /// Sends the state of the edit page of the record whose route key is `key`, which the policy
    /// must let the user update.
    ///
    /// # Panics
    ///
    /// On a schema page's form or an action's modal, which edits no record.
    #[track_caller]
    pub fn record(mut self, key: impl std::fmt::Display) -> Self {
        assert!(
            matches!(self.target, Target::Record),
            "a schema page's form and an action's modal have no record to edit"
        );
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
        self.field = Some(column.name().to_owned());
        self
    }

    /// Changes the field of `column` in the item at `index` of the repeater on `list` to `value`, as
    /// the user does, which the state already holds: `set_item(Meetup::speakers, 0, Speaker::role,
    /// "Host")` changes `speakers.0.role`.
    ///
    /// # Panics
    ///
    /// When the state holds no item at `index` of `list`.
    #[track_caller]
    pub fn set_item<L, I, C>(
        self,
        list: L,
        index: usize,
        column: C,
        value: impl IntoInput<<C::Value as FormValue>::Input>,
    ) -> Self
    where
        L: ModelColumn<M>,
        L::Value: ItemList<Item = I>,
        C: ModelColumn<I>,
        C::Value: FormValue,
    {
        let value = <C::Value as FormValue>::encode(value.into_input());
        self.set_in(list.name(), index, None, column.name(), value)
    }

    /// Changes the field of `column` in the `block` at `index` of the builder on `list` to `value`, as
    /// the user does, which the state already holds: `set_block_item(Issue::sections, 1,
    /// IssueSection::story, StoryBlock::post_id, post.id)` changes `sections.1.data.post_id`.
    ///
    /// # Panics
    ///
    /// When the state holds no block at `index` of `list`.
    #[track_caller]
    pub fn set_block_item<L, E, B, C>(
        self,
        list: L,
        index: usize,
        block: Block<E, B>,
        column: C,
        value: impl IntoInput<<C::Value as FormValue>::Input>,
    ) -> Self
    where
        L: ModelColumn<M>,
        L::Value: BlockList<Block = E>,
        C: ModelColumn<B>,
        C::Value: FormValue,
    {
        let _ = block;
        let value = <C::Value as FormValue>::encode(value.into_input());
        self.set_in(list.name(), index, Some("data"), column.name(), value)
    }

    /// Changes the field of `column` in the layout that edits the record of `relation` to `value`, as
    /// the user does: `set_related(Order::customer, Customer::country, "Japan")` changes
    /// `customer.country`.
    ///
    /// # Panics
    ///
    /// When the state holds something other than a record under the relation.
    #[track_caller]
    pub fn set_related<R, Q, N, C>(
        mut self,
        _relation: R,
        column: C,
        value: impl IntoInput<<C::Value as FormValue>::Input>,
    ) -> Self
    where
        R: Fn(&M) -> Q + 'static,
        M: HasRelation<R, Related = N>,
        C: ModelColumn<N>,
        C::Value: FormValue,
    {
        let (relation, name) = (relation_name::<R>(), column.name());
        let record = self.state.entry(relation).or_insert_with(|| json!({}));
        let Value::Object(fields) = record else {
            panic!("the state's `{relation}` isn't a record");
        };
        fields.insert(name.to_owned(), <C::Value as FormValue>::encode(value.into_input()));
        self.field = Some(format!("{relation}.{name}"));
        self
    }

    #[track_caller]
    fn set_in(mut self, list: &str, index: usize, within: Option<&str>, name: &str, value: Value) -> Self {
        let Some(item) = self
            .state
            .get_mut(list)
            .and_then(Value::as_array_mut)
            .and_then(|items| items.get_mut(index))
        else {
            panic!("the state holds no item {index} of `{list}`: set the list with its items first");
        };
        let item = match within {
            Some(member) => &mut item[member],
            None => item,
        };
        let Value::Object(fields) = item else {
            panic!("the item {index} of `{list}` isn't an object");
        };
        fields.insert(name.to_owned(), value);
        self.field = Some(match within {
            Some(member) => format!("{list}.{index}.{member}.{name}"),
            None => format!("{list}.{index}.{name}"),
        });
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

impl<M: 'static> IntoFuture for TestFormState<M> {
    type Output = FormStateResponse<M>;
    type IntoFuture = Pin<Box<dyn Future<Output = FormStateResponse<M>> + Send>>;

    fn into_future(self) -> Self::IntoFuture {
        let Some(field) = self.field else {
            panic!("a form state request changes a live field: call `set` with its column");
        };
        let body = match self.target {
            Target::NoRecord => json!({ "field": field, "state": self.state }),
            Target::Record => json!({
                "action": if self.key.is_some() { "update" } else { "create" },
                "key": self.key,
                "field": field,
                "state": self.state,
            }),
        };
        let request = self.request.json(body);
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
