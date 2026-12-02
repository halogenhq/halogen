//! Actions: typed operations that a user runs on a record from the panel (D26).
//!
//! An action is a type that implements [`Action`] for a resource, and derives its wire name:
//!
//! ```ignore
//! use halogen::{Action, ActionDefinition, ActionResult, Input, Notification, Status};
//! use laravel::auth::Access;
//! use serde::{Deserialize, Serialize};
//!
//! #[derive(Action)]
//! pub struct Publish;
//!
//! #[derive(Input, Serialize, Deserialize)]
//! pub struct PublishInput {
//!     pub published_at: Option<Timestamp>,
//! }
//!
//! impl Action<PostResource> for Publish {
//!     type Input = PublishInput;
//!
//!     fn definition(definition: ActionDefinition<Post, PublishInput>) -> ActionDefinition<Post, PublishInput> {
//!         definition
//!             .label("Publish")
//!             .requires_confirmation()
//!             .schema((DateTimePicker::new(PublishInput::published_at),))
//!             .visible(|post| !post.published)
//!     }
//!
//!     async fn authorize(user: &User, post: &Post) -> laravel::Result<Access> {
//!         Ok(PostPolicy::publish(user, post))
//!     }
//!
//!     async fn handle(post: &mut Post, _user: &User, input: PublishInput) -> laravel::Result<ActionResult> {
//!         post.update().published(true).published_at(input.published_at.unwrap_or_else(Timestamp::now)).await?;
//!         Ok(ActionResult {
//!             notification: Some(Notification::new("Published.").status(Status::Success)),
//!             ..ActionResult::default()
//!         })
//!     }
//! }
//! ```
//!
//! The resource lists its record actions in `fn record_actions(actions: Actions<Self>) -> Actions<Self>`,
//! which `#[halogen::resource]` calls: `actions.add::<Publish>()`. They are declared on the resource
//! rather than on its `Table<Post>`, because an action is typed by the resource, which knows the
//! user, while the table only knows the model.
//!
//! Nothing that reaches the server is identified by a string in code: the endpoint finds the action
//! by the name its type derives, and a test calls it as `call_action::<PostResource, Publish>(..)`.

mod definition;
mod input;

use std::future::Future;
use std::marker::PhantomData;

use laravel::auth::Access;
use serde_json::{Map, Value};

pub use self::definition::ActionDefinition;
use self::definition::RecordFn;
pub use self::input::{Input, InputField, Normalize, decode_input};
use crate::form::{Form, Operation};
use crate::resource::{BoxFuture, ModelResource};
use crate::{Notification, schema};

/// The name of an action on the wire: its type's name in kebab case, such as `publish-selected`
/// for `PublishSelected`. `#[derive(halogen::Action)]` implements it, so a renamed action shows in
/// the schema.
#[diagnostic::on_unimplemented(
    message = "`{Self}` has no action name",
    label = "derive the name of this action",
    note = "add `#[derive(halogen::Action)]` to `{Self}`"
)]
pub trait ActionName {
    const NAME: &'static str;
}

/// An action on the records of the resource `R`, such as publishing a post.
///
/// `authorize` decides whether the user may run the action on a record, usually through a policy
/// method; a record it denies doesn't offer the action, and a request that runs it anyway gets a
/// `403` with the denial's message. `handle` runs the action: it writes the record through the
/// model, as `post.update().published(true).await`, so the model's hooks and events run.
///
/// The panel runs `handle` inside the resource's write transaction, when the panel has one, and
/// dispatches [`ActionRan`](crate::events::ActionRan) after it with the changes to the form's
/// columns. An error from `handle` rolls the write back; a client error such as
/// `laravel::abort_with(409, "..")` shows its message as a danger toast.
#[diagnostic::on_unimplemented(
    message = "`{Self}` isn't an action of `{R}`",
    label = "no `impl halogen::Action<{R}>` for this type",
    note = "implement `halogen::Action<{R}>` for `{Self}`, and add it to the resource's `record_actions`"
)]
pub trait Action<R: ModelResource>: ActionName + Send + Sync + 'static {
    /// What the action's modal collects, which `handle` receives: `()` for no modal, or a struct
    /// that derives `halogen::Input`.
    type Input: Input;

    /// How the action shows, and on which records, built on `definition`, as a resource's `form`
    /// builds on the form it is given, so that the closures' records are typed.
    fn definition(definition: ActionDefinition<R::Model, Self::Input>) -> ActionDefinition<R::Model, Self::Input>;

    /// Whether `user` may run the action on `record`. `Access::deny`'s message is the error of a
    /// request that runs it anyway, and the tooltip of an action marked `authorization_tooltip()`.
    fn authorize(user: &R::User, record: &R::Model) -> impl Future<Output = laravel::Result<Access>> + Send;

    /// Runs the action on `record`, with the modal's validated `input`.
    fn handle(
        record: &mut R::Model,
        user: &R::User,
        input: Self::Input,
    ) -> impl Future<Output = laravel::Result<ActionResult>> + Send;
}

/// What a run of an action leads to: the toast it shows, and the page it goes to, such as
/// `PostResource::url(ResourcePage::Edit(&post.id))?`. Without a redirect, the user stays on the page
/// the action ran from.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ActionResult {
    pub notification: Option<Notification>,
    pub redirect: Option<String>,
}

/// The record actions of the resource `R`, in the order the rows show them.
pub struct Actions<R: ModelResource> {
    actions: Vec<RecordAction<R>>,
}

impl<R: ModelResource> Actions<R> {
    pub fn new() -> Self {
        Self { actions: Vec::new() }
    }

    /// Adds the action `A`.
    ///
    /// # Panics
    ///
    /// When the resource has an action of the same name, or when the action's modal can't be
    /// submitted: its fields' conditions read one another in a cycle, or a field is `unique`, which
    /// an action's input has no table to check against.
    pub fn add<A: Action<R>>(mut self) -> Self {
        assert!(
            self.actions.iter().all(|action| action.name() != A::NAME),
            "the action `{}` is added twice",
            A::NAME,
        );
        self.actions.push(RecordAction::new::<A>());
        self
    }

    /// The actions as the table's `recordActions`.
    pub fn to_schema(&self) -> Vec<schema::ActionItem> {
        self.actions.iter().map(|action| action.schema.clone().into()).collect()
    }

    /// The action named `name`. A name that no action has is a `404`.
    pub fn find(&self, name: &str) -> laravel::Result<&RecordAction<R>> {
        self.actions
            .iter()
            .find(|action| action.name() == name)
            .ok_or_else(|| laravel::abort(404))
    }
}

impl<R: ModelResource> Default for Actions<R> {
    fn default() -> Self {
        Self::new()
    }
}

/// An action that [`Actions::add`] registered, with its type erased.
pub struct RecordAction<R: ModelResource> {
    schema: schema::Action,
    visible: Option<Box<RecordFn<R::Model>>>,
    disabled: Option<Box<RecordFn<R::Model>>>,
    authorization_tooltip: bool,
    runner: Box<dyn Runner<R>>,
}

/// Whether a record offers an action to a user.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ActionState {
    /// The row offers the action.
    Enabled,
    /// The row shows the action, disabled, with the tooltip that tells why.
    Disabled { tooltip: Option<String> },
    /// The row doesn't show the action.
    Hidden,
}

impl<R: ModelResource> RecordAction<R> {
    fn new<A: Action<R>>() -> Self {
        let definition = A::definition(ActionDefinition::new());
        if let Some(form) = &definition.form {
            if let Err(error) = form.check(&[]) {
                panic!("the action `{}`'s modal: {error}", A::NAME);
            }
            if let Some(field) = form.fields().find(|field| field.is_unique()) {
                panic!(
                    "the action `{}` can't check that `{}` is unique: an action's input has no table",
                    A::NAME,
                    field.name(),
                );
            }
        }
        let schema = definition.to_schema(A::NAME);
        Self {
            schema,
            visible: definition.visible,
            disabled: definition.disabled,
            authorization_tooltip: definition.authorization_tooltip,
            runner: Box::new(Typed::<A, R> {
                form: definition.form,
                action: PhantomData,
            }),
        }
    }

    /// The action's wire name, such as `publish`.
    pub fn name(&self) -> &str {
        &self.schema.name
    }

    /// Whether `record` offers the action to `user`: hidden when its `visible` closure says so, or
    /// when `authorize` denies, unless the action shows the denial as a tooltip; disabled when its
    /// `disabled` closure says so.
    pub async fn state(&self, user: &R::User, record: &R::Model) -> laravel::Result<ActionState> {
        if !self.is_visible(record) {
            return Ok(ActionState::Hidden);
        }
        if let Err(denial) = self.runner.authorize(user, record).await?.authorize() {
            return Ok(match self.authorization_tooltip {
                true => ActionState::Disabled {
                    tooltip: Some(denial.to_string()),
                },
                false => ActionState::Hidden,
            });
        }
        Ok(match self.is_disabled(record) {
            true => ActionState::Disabled { tooltip: None },
            false => ActionState::Enabled,
        })
    }

    /// Checks that `record` offers the action to `user`. A request for an action that the record
    /// hides or disables is a `403`, with the message of `authorize`'s denial.
    pub async fn authorize(&self, user: &R::User, record: &R::Model) -> laravel::Result<()> {
        if !self.is_visible(record) || self.is_disabled(record) {
            return Err(laravel::abort(403));
        }
        self.runner.authorize(user, record).await?.authorize()
    }

    /// Validates `input` against the action's modal, decodes it into the action's input and runs
    /// the action on `record`. Call [`authorize`](Self::authorize) first.
    pub async fn run(
        &self,
        user: &R::User,
        record: &mut R::Model,
        input: Map<String, Value>,
    ) -> laravel::Result<ActionResult> {
        self.runner.run(user, record, input).await
    }

    fn is_visible(&self, record: &R::Model) -> bool {
        self.visible.as_ref().is_none_or(|visible| visible(record))
    }

    fn is_disabled(&self, record: &R::Model) -> bool {
        self.disabled.as_ref().is_some_and(|disabled| disabled(record))
    }
}

/// The typed half of a [`RecordAction`]: the action's own `authorize` and `handle`.
trait Runner<R: ModelResource>: Send + Sync {
    fn authorize<'a>(&'a self, user: &'a R::User, record: &'a R::Model) -> BoxFuture<'a, Access>;

    fn run<'a>(
        &'a self,
        user: &'a R::User,
        record: &'a mut R::Model,
        input: Map<String, Value>,
    ) -> BoxFuture<'a, ActionResult>;
}

struct Typed<A: Action<R>, R: ModelResource> {
    form: Option<Form<A::Input>>,
    action: PhantomData<fn() -> (A, R)>,
}

impl<A: Action<R>, R: ModelResource> Runner<R> for Typed<A, R> {
    fn authorize<'a>(&'a self, user: &'a R::User, record: &'a R::Model) -> BoxFuture<'a, Access> {
        Box::pin(A::authorize(user, record))
    }

    fn run<'a>(
        &'a self,
        user: &'a R::User,
        record: &'a mut R::Model,
        input: Map<String, Value>,
    ) -> BoxFuture<'a, ActionResult> {
        Box::pin(async move {
            let input = validate::<A::Input, _>(self.form.as_ref(), user, input).await?;
            A::handle(record, user, input).await
        })
    }
}

/// Validates `input` against the modal's `form`, as a create form validates `user`'s input, and
/// decodes what the form writes into the action's input. Without a modal, the input is empty.
async fn validate<I: Input, U: Send + Sync + 'static>(
    form: Option<&Form<I>>,
    user: &U,
    input: Map<String, Value>,
) -> laravel::Result<I> {
    let Some(form) = form else {
        return I::decode(Map::new());
    };
    let access = form.access(user).await?;
    let (states, values) = form.resolve(Operation::Create, input, None, &access)?;
    form.extend_rules(
        laravel::validation::Rules::new(),
        Operation::Create,
        &states,
        |_| -> laravel::validation::Rule { unreachable!("`Actions::add` rejects a unique field") },
    )
    .validate(&values)
    .await?;
    I::decode(values)
}

#[cfg(test)]
mod tests {
    use std::pin::pin;
    use std::task::{Context, Poll, Waker};

    use laravel::auth::Access;
    use serde::{Deserialize, Serialize};
    use serde_json::json;

    use super::*;
    use crate::form::TextInput;

    /// Runs a future that never waits, as these actions and their validation don't.
    fn ready<F: Future>(future: F) -> F::Output {
        match pin!(future).as_mut().poll(&mut Context::from_waker(Waker::noop())) {
            Poll::Ready(output) => output,
            Poll::Pending => panic!("the future waited"),
        }
    }

    #[derive(Clone)]
    struct Note {
        title: String,
    }

    struct Notes;

    impl ModelResource for Notes {
        type Model = Note;
        type User = ();
    }

    struct Publish;

    impl ActionName for Publish {
        const NAME: &'static str = "publish";
    }

    #[derive(Serialize, Deserialize)]
    struct PublishInput {
        note: String,
    }

    impl Input for PublishInput {
        fn decode(values: Map<String, Value>) -> laravel::Result<Self> {
            decode_input(values, &[])
        }
    }

    impl PublishInput {
        const NOTE: InputField<Self, String> = InputField::new("note");
    }

    impl Action<Notes> for Publish {
        type Input = PublishInput;

        fn definition(definition: ActionDefinition<Note, PublishInput>) -> ActionDefinition<Note, PublishInput> {
            definition
                .requires_confirmation()
                .schema((TextInput::new(PublishInput::NOTE).required().max_length(10),))
                .visible(|note| note.title != "hidden")
                .disabled(|note| note.title == "locked")
        }

        async fn authorize(_user: &(), note: &Note) -> laravel::Result<Access> {
            Ok(match note.title.as_str() {
                "theirs" => Access::deny("Not yours."),
                _ => Access::allow(),
            })
        }

        async fn handle(note: &mut Note, _user: &(), input: PublishInput) -> laravel::Result<ActionResult> {
            note.title = input.note;
            Ok(ActionResult::default())
        }
    }

    struct Archive;

    impl ActionName for Archive {
        const NAME: &'static str = "archive";
    }

    impl Action<Notes> for Archive {
        type Input = ();

        fn definition(definition: ActionDefinition<Note>) -> ActionDefinition<Note> {
            definition.label("Put away").authorization_tooltip()
        }

        async fn authorize(_user: &(), _note: &Note) -> laravel::Result<Access> {
            Ok(Access::deny("Archived notes stay."))
        }

        async fn handle(_note: &mut Note, _user: &(), _input: ()) -> laravel::Result<ActionResult> {
            Ok(ActionResult::default())
        }
    }

    fn note(title: &str) -> Note {
        Note { title: title.into() }
    }

    fn actions() -> Actions<Notes> {
        Actions::new().add::<Publish>().add::<Archive>()
    }

    fn input(value: Value) -> Map<String, Value> {
        match value {
            Value::Object(map) => map,
            _ => unreachable!(),
        }
    }

    #[test]
    fn actions_are_the_table_record_actions() {
        let schema = serde_json::to_value(actions().to_schema()).unwrap();
        assert_eq!(schema[0]["name"], json!("publish"));
        assert_eq!(schema[0]["label"], json!("Publish"));
        assert_eq!(schema[0]["requiresConfirmation"], json!(true));
        assert_eq!(schema[0]["schema"][0]["name"], json!("note"));
        assert_eq!(
            schema[1],
            json!({ "name": "archive", "label": "Put away", "requiresConfirmation": false })
        );
    }

    #[test]
    #[should_panic(expected = "the action `publish` is added twice")]
    fn an_action_is_added_once() {
        let _ = Actions::<Notes>::new().add::<Publish>().add::<Publish>();
    }

    #[test]
    fn an_unknown_action_is_not_found() {
        let actions = actions();
        assert_eq!(
            actions.find("unpublish").err().map(|error| error.status().as_u16()),
            Some(404)
        );
    }

    #[test]
    fn a_record_offers_an_action_that_its_closures_and_policy_allow() {
        let actions = actions();
        let (publish, archive) = (actions.find("publish").unwrap(), actions.find("archive").unwrap());
        let state = |action: &RecordAction<Notes>, title: &str| ready(action.state(&(), &note(title))).unwrap();
        assert_eq!(state(publish, "mine"), ActionState::Enabled);
        assert_eq!(state(publish, "hidden"), ActionState::Hidden);
        assert_eq!(state(publish, "theirs"), ActionState::Hidden);
        assert_eq!(state(publish, "locked"), ActionState::Disabled { tooltip: None });
        assert_eq!(
            state(archive, "mine"),
            ActionState::Disabled {
                tooltip: Some("Archived notes stay.".into())
            }
        );

        let denial = |title: &str| ready(publish.authorize(&(), &note(title))).err();
        assert!(denial("mine").is_none());
        for title in ["hidden", "theirs", "locked"] {
            assert_eq!(denial(title).map(|error| error.status().as_u16()), Some(403), "{title}");
        }
        assert_eq!(denial("theirs").unwrap().to_string(), "Not yours.");
    }

    #[test]
    fn a_run_validates_and_decodes_the_input() {
        let actions = actions();
        let publish = actions.find("publish").unwrap();
        let mut record = note("mine");
        for invalid in [json!({ "note": "far too long" }), json!({})] {
            let error = ready(publish.run(&(), &mut record, input(invalid))).unwrap_err();
            assert_eq!(error.status().as_u16(), 422);
        }
        assert_eq!(record.title, "mine");

        ready(publish.run(&(), &mut record, input(json!({ "note": "Done", "extra": 1 })))).unwrap();
        assert_eq!(record.title, "Done");
    }
}
