use std::fmt;

use laravel::validation::{Rule, Rules};
use serde_json::{Map, Value};

use super::children::Untrashed;
use super::model::ModelFacts;
use super::record_files::{FileHolders, RecordFiles};
use super::viewer::ErasedUser;
use super::writes::EditForm;
use crate::activity_log::runs::Written;
use crate::events::Origin;
use crate::form::{ChildPolicy, FormSpec, Operation};
use crate::macro_support::{FormInput, untrashed_condition, written_by};
use crate::resource::writes::database_transactions;
use crate::resource::{BoxFuture, ErasedRecord, Resource, Write};
use crate::{PanelUser, RecordAbility};

/// The panel's user who writes a resource's records, with the resources of the relationships' related
/// models, which check the records that a save chooses and authorize those that it writes beside its
/// own.
pub trait Writer: Send + Sync {
    /// The user.
    fn user(&self) -> ErasedUser<'_>;

    /// Validates `write` for `operation` through `form`, as [`FormInput::validate`] does.
    #[expect(clippy::too_many_arguments, reason = "each is one of the validation's")]
    fn validate<'a>(
        &'a self,
        form: &'a FormSpec,
        operation: Operation,
        write: Write,
        record: Option<&'a Map<String, Value>>,
        rules: Rules,
        required: &'a [&'a str],
        unique: &'a mut (dyn FnMut(&'static str) -> Rule + Send),
    ) -> BoxFuture<'a, FormInput>;

    /// Checks the records that the relationships of `input` choose, as [`FormInput::check_relationships`]
    /// does.
    fn check_relationships<'a>(
        &'a self,
        input: &'a FormInput,
        form: &'a FormSpec,
        record: Option<&'a Map<String, Value>>,
        except: Option<&'a str>,
        operation: Operation,
    ) -> BoxFuture<'a, ()>;

    /// Stops a Precognition request once `input` is valid, as [`FormInput::stop_precognition`] does.
    fn stop_precognition<'a>(
        &'a self,
        input: &'a FormInput,
        form: &'a FormSpec,
        operation: Operation,
        decode: &'a mut (dyn FnMut(&mut FormInput) + Send),
    ) -> BoxFuture<'a, ()>;

    /// Whether the field `field` has the resource of its related model.
    fn has_related(&self, field: &str) -> bool;

    /// The panel, the actor and the origin of the write, which its events carry.
    fn written_by(&self) -> laravel::Result<(String, Value, Origin)>;

    /// What the activity log reads of the write beside its events.
    fn written(&self) -> Written;

    /// Whether the panel wraps the write in a database transaction, unless `declared`, the resource's
    /// own setting, decides.
    fn database_transactions(&self, declared: Option<bool>) -> BoxFuture<'_, bool>;

    /// The policy of the related records of the has-many repeater, or the layout, at `path`.
    fn child_policy(&self, path: &str) -> laravel::Result<Box<dyn ChildAccess + '_>>;

    /// What keeps the records of a model out of the trash of its resource in the panel.
    fn untrashed(&self) -> Untrashed;

    /// The files that go with `record`, a record of `model`'s, as the panel's forms hold them, and as `form` does, the
    /// form of a relation manager.
    fn record_files<'a>(
        &'a self,
        form: Option<EditForm<'a>>,
        model: &'a ModelFacts,
        record: &'a ErasedRecord<'a>,
    ) -> BoxFuture<'a, RecordFiles>;

    /// Where the panel's records, and those of `form`, hold their files, or `None` without a panel of the user's.
    fn file_holders<'a>(&'a self, form: EditForm<'a>) -> BoxFuture<'a, Option<FileHolders>>;
}

/// What the user may do to the related records of a has-many repeater, or of a layout.
pub trait ChildAccess: Send + Sync {
    /// Whether the policy lets the user create a related record.
    fn can_create(&mut self) -> BoxFuture<'_, bool>;

    /// Whether the policy lets the user `ability` `record`.
    fn allows<'a>(&'a self, record: &'a ErasedRecord<'a>, ability: RecordAbility) -> BoxFuture<'a, bool>;

    /// Fails with a `403` unless the policy lets the user create a related record.
    fn authorize_create(&mut self) -> BoxFuture<'_, ()>;

    /// Fails with the policy's denial unless it lets the user `ability` `record`.
    fn authorize<'a>(&'a self, record: &'a ErasedRecord<'a>, ability: RecordAbility) -> BoxFuture<'a, ()>;

    /// Puts `record` in the trash of its model's resource, or gives it back when that keeps none.
    fn trash(&self, record: ErasedRecord<'static>) -> BoxFuture<'_, Option<ErasedRecord<'static>>>;
}

/// The writer of `user`, with `related`, the resources of the relationships' related models by field.
pub struct Writing<'a, U> {
    user: &'a U,
    related: &'a [(&'a str, &'a dyn Resource<U>)],
}

impl<'a, U: PanelUser> Writing<'a, U> {
    /// The writer of `user`.
    pub fn new(user: &'a U, related: &'a [(&'a str, &'a dyn Resource<U>)]) -> Self {
        Self { user, related }
    }
}

impl<U> fmt::Debug for Writing<'_, U> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.debug_struct("Writing").finish_non_exhaustive()
    }
}

impl<U: PanelUser> Writer for Writing<'_, U> {
    fn user(&self) -> ErasedUser<'_> {
        ErasedUser::new(self.user)
    }

    fn validate<'a>(
        &'a self,
        form: &'a FormSpec,
        operation: Operation,
        write: Write,
        record: Option<&'a Map<String, Value>>,
        rules: Rules,
        required: &'a [&'a str],
        unique: &'a mut (dyn FnMut(&'static str) -> Rule + Send),
    ) -> BoxFuture<'a, FormInput> {
        Box::pin(FormInput::validate(
            form, operation, self.user, write, record, rules, required, unique,
        ))
    }

    fn check_relationships<'a>(
        &'a self,
        input: &'a FormInput,
        form: &'a FormSpec,
        record: Option<&'a Map<String, Value>>,
        except: Option<&'a str>,
        operation: Operation,
    ) -> BoxFuture<'a, ()> {
        Box::pin(input.check_relationships(form, self.user, self.related, record, except, operation))
    }

    fn stop_precognition<'a>(
        &'a self,
        input: &'a FormInput,
        form: &'a FormSpec,
        operation: Operation,
        decode: &'a mut (dyn FnMut(&mut FormInput) + Send),
    ) -> BoxFuture<'a, ()> {
        Box::pin(input.stop_precognition(form, operation, self.user, decode))
    }

    fn has_related(&self, field: &str) -> bool {
        self.related.iter().any(|(name, _)| *name == field)
    }

    fn written_by(&self) -> laravel::Result<(String, Value, Origin)> {
        written_by(self.user)
    }

    fn written(&self) -> Written {
        Written::by(self.user)
    }

    fn database_transactions(&self, declared: Option<bool>) -> BoxFuture<'_, bool> {
        Box::pin(async move { Ok(database_transactions::<U>(declared).await) })
    }

    fn child_policy(&self, path: &str) -> laravel::Result<Box<dyn ChildAccess + '_>> {
        Ok(Box::new(ChildPolicy::new(self.related, path, self.user)?))
    }

    fn untrashed(&self) -> Untrashed {
        untrashed_condition::<U>
    }

    fn record_files<'a>(
        &'a self,
        form: Option<EditForm<'a>>,
        model: &'a ModelFacts,
        record: &'a ErasedRecord<'a>,
    ) -> BoxFuture<'a, RecordFiles> {
        Box::pin(async move {
            // Without a panel of the user's, no form stored a file.
            let Ok(panel) = crate::panel::current::<U>().await else {
                return Ok(RecordFiles::default());
            };
            RecordFiles::of(panel.edit_forms().chain(form), model, record).await
        })
    }

    fn file_holders<'a>(&'a self, form: EditForm<'a>) -> BoxFuture<'a, Option<FileHolders>> {
        Box::pin(async move {
            let panel = crate::panel::current::<U>().await.ok();
            Ok(panel.map(|panel| FileHolders::of(panel.edit_forms().chain([form]))))
        })
    }
}

impl<U: PanelUser> ChildAccess for ChildPolicy<'_, U> {
    fn can_create(&mut self) -> BoxFuture<'_, bool> {
        Box::pin(ChildPolicy::can_create(self))
    }

    fn allows<'a>(&'a self, record: &'a ErasedRecord<'a>, ability: RecordAbility) -> BoxFuture<'a, bool> {
        Box::pin(async move { Ok(self.access(record, ability).await?.allowed()) })
    }

    fn authorize_create(&mut self) -> BoxFuture<'_, ()> {
        Box::pin(ChildPolicy::authorize_create(self))
    }

    fn authorize<'a>(&'a self, record: &'a ErasedRecord<'a>, ability: RecordAbility) -> BoxFuture<'a, ()> {
        Box::pin(ChildPolicy::authorize(self, record, ability))
    }

    fn trash(&self, record: ErasedRecord<'static>) -> BoxFuture<'_, Option<ErasedRecord<'static>>> {
        Box::pin(ChildPolicy::trash(self, record))
    }
}
