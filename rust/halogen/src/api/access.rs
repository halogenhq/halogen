use std::fmt;
use std::marker::PhantomData;

use serde::Serialize;

use crate::Input;
use crate::action::ActionName;
use crate::form::FormData;
use crate::model_column::IntoModelColumns;
use crate::relation_manager::OwnedBy;
use crate::resource::engine::managers::ManagesRelation;
use crate::resource::{Exposure, InputMapping, ModelResource, Representation};

/// What a resource opens to scripts through the panel's HTTP API, which its `fn api` returns:
/// nothing by default, since an API route asks no client for consent, and each read, write, action
/// and relation manager as it opens them, never the fields it keeps out. Opening one to the API
/// opens nothing to the MCP server, nor the other way round (S-PR-03).
///
/// ```ignore
/// fn api() -> ApiAccess<Self> {
///     ApiAccess::read()
///         .bulk_action::<ApproveSelected>()
///         .without_fields([Comment::author_ip])
/// }
/// ```
///
/// The credential's scopes and the user's policies narrow what it opens. An action, a bulk action or
/// a relation manager that the resource doesn't have fails the panel's boot, naming both.
pub struct ApiAccess<R> {
    exposure: Exposure,
    resource: PhantomData<fn() -> R>,
}

impl<R: ModelResource> ApiAccess<R> {
    fn of(exposure: Exposure) -> Self {
        Self {
            exposure,
            resource: PhantomData,
        }
    }

    /// Nothing at all, as a resource that declares no `fn api` opens.
    pub fn none() -> Self {
        Self::of(Exposure::none())
    }

    /// The records' reads: listing and reading them.
    pub fn read() -> Self {
        Self::of(Exposure::read())
    }

    /// Opens creating a record.
    #[must_use]
    pub fn create(mut self) -> Self {
        self.exposure.creates = true;
        self
    }

    /// Opens updating a record.
    #[must_use]
    pub fn update(mut self) -> Self {
        self.exposure.updates = true;
        self
    }

    /// Opens deleting a record.
    #[must_use]
    pub fn delete(mut self) -> Self {
        self.exposure.deletes = true;
        self
    }

    /// Opens the action `A`, which the resource runs on a record or on none.
    #[must_use]
    pub fn action<A: ActionName>(mut self) -> Self {
        self.exposure.push_action(A::NAME);
        self
    }

    /// Opens the bulk action `A`, which the resource's toolbar runs on selected records.
    #[must_use]
    pub fn bulk_action<A: ActionName>(mut self) -> Self {
        self.exposure.push_bulk_action(A::NAME);
        self
    }

    /// Opens the relation manager `M`'s attach, detach, associate and dissociate, as the resource
    /// lists it among its `relation_managers`.
    #[must_use]
    pub fn relation_manager<M>(mut self) -> Self
    where
        M: ManagesRelation<R::User> + OwnedBy<R::Model> + Default,
    {
        self.exposure.push_relation_manager(M::default().relationship());
        self
    }

    /// Keeps `columns` out of every answer, whoever asks, and so out of every search, filter and
    /// sort too: `without_fields([Comment::author_ip])`.
    #[must_use]
    pub fn without_fields(mut self, columns: impl IntoModelColumns<R::Model>) -> Self {
        self.exposure.exclude_fields(columns.into_names());
        self
    }

    /// What the resource is for, which the API's document describes it with.
    #[must_use]
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.exposure.description = Some(description.into());
        self
    }

    /// Answers for a record with `T`, built from it, in place of the pages' projection, so a script
    /// reads a shape that a change to the View page or the table leaves alone. Its JSON Schema
    /// describes it in the API's document.
    #[must_use]
    pub fn representation<T>(mut self) -> Self
    where
        T: Serialize + schemars::JsonSchema + for<'a> From<&'a R::Model> + 'static,
    {
        self.exposure.representation = Some(Representation::of::<R::Model, T>());
        self
    }

    /// Takes `I` for a write in place of the form's input, which it turns into the form's state, so
    /// a script writes a simpler or stabler shape than the form's. The form's rules still validate
    /// the state it turns into.
    #[must_use]
    pub fn input<I>(mut self) -> Self
    where
        I: Input + Into<FormData<R::Model>>,
    {
        self.exposure.input = Some(InputMapping::of::<R::Model, I>());
        self
    }
}

impl<R> From<ApiAccess<R>> for Exposure {
    fn from(access: ApiAccess<R>) -> Self {
        access.exposure
    }
}

impl<R> fmt::Debug for ApiAccess<R> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("ApiAccess").field(&self.exposure).finish()
    }
}
