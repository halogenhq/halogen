use std::future::Future;
use std::marker::PhantomData;
use std::sync::Arc;

use laravel::time::{Span, ZonedDateTimeArithmetic};

use crate::resource::BoxFuture;

pub(crate) const DEFAULT_RETENTION_DAYS: i64 = 30;

/// The table of the collaborative fields' drafts, which the host's model implements with
/// `#[derive(halogen::CollaborationDraftStore)]`: one draft per document, a field of a record of a resource of
/// a panel, which holds the Yjs document's state, every update merged into it.
#[diagnostic::on_unimplemented(
    message = "`{Self}` doesn't keep the drafts of collaborative fields",
    label = "derive `halogen::CollaborationDraftStore` for this `#[model]`",
    note = "add `#[derive(halogen::CollaborationDraftStore)]` to `{Self}`, or run `halogen:install --collaboration`, \
            which writes the model and its migration"
)]
pub trait CollaborationDraftStore: Send + Sync + 'static {
    /// The document's draft, if it has one.
    fn find(document: &Document<'_>) -> impl Future<Output = laravel::Result<Option<Draft>>> + Send;

    /// Stores `state` as the document's first draft, and returns whether it did: `false` when the
    /// document already has one, which another browser stored first.
    fn create(document: &Document<'_>, state: Vec<u8>) -> impl Future<Output = laravel::Result<bool>> + Send;

    /// Replaces the state of the document's draft whose version is `version` with `state`, as the
    /// next version, and returns whether it did: `false` when another write changed the draft
    /// since it was read, or it is gone.
    fn replace(
        document: &Document<'_>,
        version: i64,
        state: Vec<u8>,
    ) -> impl Future<Output = laravel::Result<bool>> + Send;

    /// Deletes the drafts of the panel at `panel` that no edit changed since `before`, in RFC 3339,
    /// and returns how many it deleted.
    fn prune(panel: &str, before: &str) -> impl Future<Output = laravel::Result<u64>> + Send;
}

/// One collaborative document: the field `field` of the record whose primary key is `key`, of the
/// resource `resource` of the panel at `panel`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct Document<'a> {
    /// The panel's path, such as `/admin`.
    pub panel: &'a str,
    /// The resource's slug, such as `posts`.
    pub resource: &'a str,
    /// The record's primary key, as text, which stays the same when a save changes its route key.
    pub key: &'a str,
    /// The field's name, such as `content`.
    pub field: &'a str,
}

impl<'a> Document<'a> {
    /// The document of `field` of the record of `resource` whose key is `key`, in the panel at `panel`.
    pub const fn new(panel: &'a str, resource: &'a str, key: &'a str, field: &'a str) -> Self {
        Self {
            panel,
            resource,
            key,
            field,
        }
    }
}

/// A document's stored draft.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct Draft {
    /// The Yjs document's state, as one update in Yjs's first encoding.
    pub state: Vec<u8>,
    /// How many times the state changed, which a replace checks so that no update is lost.
    pub version: i64,
}

impl Draft {
    /// The draft whose state is `state`, at `version`.
    pub const fn new(state: Vec<u8>, version: i64) -> Self {
        Self { state, version }
    }
}

pub(crate) trait PanelDrafts: Send + Sync {
    fn find<'a>(&'a self, document: &'a Document<'a>) -> BoxFuture<'a, Option<Draft>>;

    fn create<'a>(&'a self, document: &'a Document<'a>, state: Vec<u8>) -> BoxFuture<'a, bool>;

    fn replace<'a>(&'a self, document: &'a Document<'a>, version: i64, state: Vec<u8>) -> BoxFuture<'a, bool>;

    fn prune<'a>(&'a self, panel: &'a str, before: &'a str) -> BoxFuture<'a, u64>;
}

struct Store<S>(PhantomData<fn() -> S>);

impl<S: CollaborationDraftStore> PanelDrafts for Store<S> {
    fn find<'a>(&'a self, document: &'a Document<'a>) -> BoxFuture<'a, Option<Draft>> {
        Box::pin(S::find(document))
    }

    fn create<'a>(&'a self, document: &'a Document<'a>, state: Vec<u8>) -> BoxFuture<'a, bool> {
        Box::pin(S::create(document, state))
    }

    fn replace<'a>(&'a self, document: &'a Document<'a>, version: i64, state: Vec<u8>) -> BoxFuture<'a, bool> {
        Box::pin(S::replace(document, version, state))
    }

    fn prune<'a>(&'a self, panel: &'a str, before: &'a str) -> BoxFuture<'a, u64> {
        Box::pin(S::prune(panel, before))
    }
}

#[derive(Clone)]
pub(crate) struct Drafts {
    pub(crate) store: Arc<dyn PanelDrafts>,
    pub(crate) retention: ZonedDateTimeArithmetic,
}

impl Drafts {
    pub(crate) fn of<S: CollaborationDraftStore>() -> Self {
        Self {
            store: Arc::new(Store::<S>(PhantomData)),
            retention: Span::new().days(DEFAULT_RETENTION_DAYS).into(),
        }
    }
}
