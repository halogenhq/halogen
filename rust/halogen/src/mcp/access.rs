use std::fmt;
use std::marker::PhantomData;

use crate::action::ActionName;
use crate::model_column::IntoModelColumns;
use crate::resource::{Exposure, ModelResource};

/// What a resource opens to AI clients through the panel's MCP server, which its `fn mcp` returns:
/// its reads by default, as when it declares none (D49), each write and action as it opens them, and
/// never the fields it keeps out.
///
/// ```ignore
/// fn mcp() -> McpAccess<Self> {
///     McpAccess::read()
///         .description("The magazine's posts, from pitch to publication.")
///         .update()
///         .action::<Publish>()
///         .without_fields([Post::fee])
/// }
/// ```
///
/// The credential's scopes and the user's policies narrow what it opens, and never the other way
/// round (see [`ai::can`](crate::ai::can)). An action or a bulk action that the resource doesn't
/// run fails the panel's boot, naming both.
///
/// **Experimental:** outside 1.0's compatibility promise until the server moves onto laravel-rust's
/// own MCP (D60).
pub struct McpAccess<R> {
    exposure: Exposure,
    resource: PhantomData<fn() -> R>,
}

impl<R: ModelResource> McpAccess<R> {
    fn of(exposure: Exposure) -> Self {
        Self {
            exposure,
            resource: PhantomData,
        }
    }

    /// The records' reads: listing, reading and searching them, which a resource opens when it
    /// declares nothing.
    pub fn read() -> Self {
        Self::of(Exposure::read())
    }

    /// Nothing at all: the resource stays out of what the server describes, and its records out of
    /// every tool.
    pub fn none() -> Self {
        Self::of(Exposure::none())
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

    /// Keeps `columns` out of every answer, whoever asks, and so out of every search, filter, sort
    /// and aggregate too: `without_fields([Post::fee])`.
    #[must_use]
    pub fn without_fields(mut self, columns: impl IntoModelColumns<R::Model>) -> Self {
        self.exposure.exclude_fields(columns.into_names());
        self
    }

    /// What the resource is for, which tells the model when to reach for it.
    #[must_use]
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.exposure.description = Some(description.into());
        self
    }
}

impl<R> From<McpAccess<R>> for Exposure {
    fn from(access: McpAccess<R>) -> Self {
        access.exposure
    }
}

impl<R> fmt::Debug for McpAccess<R> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("McpAccess").field(&self.exposure).finish()
    }
}
