//! Where Halogen keeps what isn't a resource's model: the record stores, and the tables of the
//! panel's features, each a trait that this module exports.
//!
//! A [`RecordStore`] holds records that live elsewhere than a model's table, such as the files of a
//! disk's folder or the entries of another service: it lists them as a [`TableSource`] fills a
//! table, and finds, creates, updates and deletes them as far as its
//! [`CAPABILITIES`](RecordStore::CAPABILITIES) say, which the panel checks at boot against what the
//! resource does with them. The record is a `#[derive(halogen::Row)]` struct,
//! whose fields bind the columns, fields and entries as a model's columns do, so a misspelled field
//! fails to compile. Its key, the field marked `#[row(key)]`, names the record in the resource's URLs
//! and ends every sort of its list, so that the list keeps one order from page to page.
//! `#[halogen::resource(store = MediaStore, policy = MediaPolicy)]` declares a resource over a store,
//! in place of `model = ..`.
//!
//! The features' tables are `#[model]`s that a derive of the trait's name implements the trait
//! for, written after `#[model(..)]`, with the panel's user in its attribute:
//!
//! ```ignore
//! #[model(table = "saved_views")]
//! #[derive(halogen::SavedViewStore)]
//! #[saved_view(user = User)]
//! pub struct SavedView { /* the columns that `halogen:install --saved-views` writes */ }
//! ```
//!
//! | Trait | Derive and attribute | Panel |
//! |---|---|---|
//! | [`DatabaseNotificationStore`] | `DatabaseNotificationStore`, `#[database_notification(user = User)]` | `database_notifications::<S>()` |
//! | [`ActivityLogStore`] | `ActivityLogStore`, `#[activity_log(user = User)]` | `activity_log::<S>()` |
//! | [`DiscussionStore`] | `DiscussionStore`, `#[discussion(user = User, search = [User::name])]` | `discussions::<S>()` |
//! | [`DiscussionMuteStore`] | `DiscussionMuteStore`, `#[discussion_mute(user = User)]` | `discussion_mutes::<S>()` |
//! | [`CollaborationDraftStore`] | `CollaborationDraftStore` | `collaboration_drafts::<S>()` |
//! | [`SavedViewStore`] | `SavedViewStore`, `#[saved_view(user = User)]` | `saved_views::<S>()` |
//! | [`DashboardLayoutStore`] | `DashboardLayoutStore`, `#[dashboard_layout(user = User)]` | `dashboard_layouts::<S>()` |
//! | [`AccessTokenStore`] | `AccessTokenStore`, `#[access_token(user = User)]` | `access_tokens::<S>()` |
//! | [`ConversationStore`] | `ConversationStore`, `#[conversation(user = User, messages = ConversationMessage)]` | `conversations::<S>()` |
//! | [`ScreenStore`] | `ScreenStore`, `#[screen(user = User)]` | `screens::<S>()` |
//! | [`OauthStore`] and [`EnterpriseIdentityStore`] | `OauthStore`, `#[oauth(user = User)]` | `oauth::<S>()` |
//!
//! Each `has_table`, which `halogen:doctor` asks, defaults to the model's table on the model's
//! connection.
//!
//! A host may implement any of them itself, over tables of its own or another service. The derives and such a
//! store follow one rule: a method that a trait gains after its first release has a default body, which leaves
//! out what the store can't answer, so that a store written before it still compiles.

pub(crate) mod declaration;
mod engine;
pub(crate) mod hooks;
mod query;
mod typed;

use std::future::Future;

pub use query::{Stored, record_key};

pub use crate::activity_log::store::ActivityLogStore;
pub use crate::ai::oauth::store::{EnterpriseIdentityStore, OauthStore};
pub use crate::ai::tokens::AccessTokenStore;
pub use crate::assistant::{
    ConversationCursor, ConversationRow, ConversationStore, MessageRow, NewConversation, NewMessage,
};
pub use crate::collaboration::drafts::CollaborationDraftStore;
pub use crate::dashboard_layouts::store::DashboardLayoutStore;
pub use crate::database_notifications::store::DatabaseNotificationStore;
pub use crate::discussions::mutes::DiscussionMuteStore;
pub use crate::discussions::store::DiscussionStore;
pub use crate::saved_views::store::SavedViewStore;
pub use crate::screens::{NewScreen, PinnedScreen, ScreenChanges, ScreenStore, StoredScreen};

use crate::form::FormData;
use crate::table::{Row, SourceOffer, TableSource, TableSpec};

/// What a [`RecordStore`] can do besides listing its records.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Capability {
    /// It finds a record by its key, which the View and edit pages and every record action read.
    Find,
    /// It creates a record from the form's data, which the Create page writes through.
    Create,
    /// It writes the form's data over a record, which the edit page saves through.
    Update,
    /// It deletes a record, which the delete actions run.
    Delete,
    /// It tells a record that is gone from one that the user may not see, which
    /// [`find`](RecordStore::find) answers alike. The activity log asks it, so that the entries of a
    /// record that is gone, its deletion among them, show.
    Exists,
}

impl Capability {
    /// The store's method that the capability stands for.
    pub fn method(self) -> &'static str {
        match self {
            Self::Find => "find",
            Self::Create => "create",
            Self::Update => "update",
            Self::Delete => "delete",
            Self::Exists => "exists",
        }
    }
}

/// Where a resource's records come from when no model reads them, such as the images of the public
/// disk's `media/` folder. It lists them as a [`TableSource`], for the user, as the list's query asks,
/// sorted by the record's key after every requested sort.
///
/// Each other method is optional: the store names those it implements in
/// [`CAPABILITIES`](Self::CAPABILITIES), and the panel fails to boot when the resource has a page or
/// an action that needs one the store doesn't name, such as an Edit page over a store that doesn't
/// [`update`](Self::update). A method that the store doesn't implement fails when it is called.
///
/// Every method receives the user, so a store reaches only what the user may see, and a key outside
/// that is a record it doesn't [`find`](Self::find).
#[diagnostic::on_unimplemented(
    message = "`{Self}` isn't a record store for a `{U}`",
    label = "no `impl halogen::store::RecordStore<{U}>` for this type",
    note = "implement `halogen::store::RecordStore<{U}>` for `{Self}`, beside the `TableSource<{U}>` that lists its \
            records"
)]
pub trait RecordStore<U>: TableSource<U> {
    /// What the store can do besides listing its records.
    const CAPABILITIES: &'static [Capability] = &[];

    /// The version of `record` (D24), such as its modification time or a hash of its contents, which
    /// the edit page sends back with its save, and which [`update`](Self::update) receives to tell
    /// whether another save changed the record since. A store without one takes every save.
    fn version(&self, record: &Self::Row) -> Option<String> {
        let _ = record;
        None
    }

    /// The record whose key is `key`, as `user` may see it, or `None` when there is none.
    fn find(&self, key: &str, user: &U) -> impl Future<Output = laravel::Result<Option<Self::Row>>> + Send {
        let _ = (key, user);
        async { Err(unsupported::<U, Self>(Capability::Find)) }
    }

    /// Creates a record from the form's validated `data`, and returns it.
    fn create(&self, data: FormData<Self::Row>, user: &U) -> impl Future<Output = laravel::Result<Self::Row>> + Send {
        let _ = (data, user);
        async { Err(unsupported::<U, Self>(Capability::Create)) }
    }

    /// Writes the form's validated `data` over the record whose key is `key`, unless its version is
    /// no longer `version`, the one that the edit page was given.
    fn update(
        &self,
        key: &str,
        version: Option<&str>,
        data: FormData<Self::Row>,
        user: &U,
    ) -> impl Future<Output = laravel::Result<Stored<Self::Row>>> + Send {
        let _ = (key, version, data, user);
        async { Err(unsupported::<U, Self>(Capability::Update)) }
    }

    /// Deletes the record whose key is `key`.
    fn delete(&self, key: &str, user: &U) -> impl Future<Output = laravel::Result<()>> + Send {
        let _ = (key, user);
        async { Err(unsupported::<U, Self>(Capability::Delete)) }
    }

    /// Whether the store holds a record whose key is `key`, whoever may see it.
    fn exists(&self, key: &str) -> impl Future<Output = laravel::Result<bool>> + Send {
        let _ = key;
        async { Err(unsupported::<U, Self>(Capability::Exists)) }
    }
}

// The boot check keeps the panel from calling it.
fn unsupported<U, S: RecordStore<U> + ?Sized>(capability: Capability) -> laravel::Error {
    laravel::Error::msg(format!(
        "the store `{}` doesn't {}",
        std::any::type_name::<S>(),
        capability.method()
    ))
}

/// What a store-backed resource does with its records, from its pages and actions, each of which needs
/// its store to be able to do something.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct StoreUse {
    /// It has a View page.
    pub view: bool,
    /// It has a Create page, or a create action.
    pub create: bool,
    /// It has an Edit page, or an edit action.
    pub edit: bool,
    /// It has a delete action, on a record or in bulk, other than one whose `delete_with` replaces the
    /// store's delete.
    pub delete: bool,
    /// It has another record action or bulk action, which runs on a record that the store finds.
    pub actions: bool,
}

impl StoreUse {
    fn needs(self) -> impl Iterator<Item = (Capability, &'static str, Option<&'static str>)> {
        let (view, create, edit) = (
            Some("without_view_page"),
            Some("without_create_page"),
            Some("without_edit_page"),
        );
        [
            (self.view, Capability::Find, "a View page", view),
            (self.create, Capability::Create, "a Create page", create),
            (self.edit, Capability::Find, "an Edit page", edit),
            (self.edit, Capability::Update, "an Edit page", edit),
            (self.delete, Capability::Find, "a delete action", None),
            (self.delete, Capability::Delete, "a delete action", None),
            (self.actions, Capability::Find, "a record action", None),
        ]
        .into_iter()
        .filter(|(used, ..)| *used)
        .map(|(_, capability, by, opt_out)| (capability, by, opt_out))
    }
}

/// What the resource `owner`, whose records the store `S` holds, does with them that `S` can't, and
/// what its `table` claims that `S` can't do, each as a sentence that names both. The panel refuses
/// to boot with any.
///
/// A store must sort by its record's key, with which every sort of its list ends, so that a record
/// never shows on two pages of the list or on none.
pub(crate) fn store_problems<U, S: RecordStore<U>>(owner: &str, uses: StoreUse, table: &TableSpec) -> Vec<String> {
    let store = std::any::type_name::<S>();
    let mut problems: Vec<String> = Vec::new();
    for (capability, by, opt_out) in uses.needs() {
        if S::CAPABILITIES.contains(&capability) {
            continue;
        }
        let problem = format!(
            "{owner} has {by}, which its store `{store}` can't serve: the store's capabilities don't name `{}`",
            capability.method()
        );
        let problem = match opt_out {
            Some(opt_out) => format!("{problem}. Implement it, or leave the page out with `{opt_out}`"),
            None => problem,
        };
        if !problems.contains(&problem) {
            problems.push(problem);
        }
    }
    let key = <S::Row as Row>::KEY;
    let sources = SourceOffer::of::<U, S>().problems(owner, table);
    if !S::SORTABLE.contains(&key) && !sources.iter().any(|problem| problem.contains(&format!("`{key}`"))) {
        problems.push(format!(
            "{owner}'s store `{store}` doesn't sort by the record's key `{key}`, with which every list of its \
             records ends"
        ));
    }
    problems.extend(sources);
    problems
}

#[cfg(test)]
mod tests {
    use serde::Serialize;

    use super::*;
    use crate::table::{RowField, SourcePage, SourceQuery, Table, TextColumn};

    #[derive(Debug, Clone, PartialEq, Serialize)]
    struct Image {
        path: String,
        size: i64,
    }

    impl Image {
        #[allow(non_upper_case_globals)]
        const path: RowField<Self, String> = RowField::new("path");
        #[allow(non_upper_case_globals)]
        const size: RowField<Self, i64> = RowField::new("size");
    }

    impl Row for Image {
        const NAME: &'static str = "Image";
        const KEY: &'static str = "path";
    }

    struct Folder;

    impl TableSource<()> for Folder {
        type Row = Image;

        const SORTABLE: &'static [&'static str] = &["path", "size"];

        async fn records(&self, _query: &SourceQuery, _user: &()) -> laravel::Result<SourcePage<Image>> {
            Ok(SourcePage::new(Vec::new()).total(0))
        }
    }

    impl RecordStore<()> for Folder {
        const CAPABILITIES: &'static [Capability] = &[Capability::Find, Capability::Delete];

        async fn find(&self, key: &str, _user: &()) -> laravel::Result<Option<Image>> {
            Ok((key == "media/cover.png").then(|| Image {
                path: key.to_owned(),
                size: 1024,
            }))
        }
    }

    struct Feed;

    impl TableSource<()> for Feed {
        type Row = Image;

        async fn records(&self, _query: &SourceQuery, _user: &()) -> laravel::Result<SourcePage<Image>> {
            Ok(SourcePage::new(Vec::new()))
        }
    }

    impl RecordStore<()> for Feed {}

    fn table() -> TableSpec {
        Table::new()
            .columns((TextColumn::new(Image::path).sortable(), TextColumn::new(Image::size)))
            .into()
    }

    #[test]
    fn a_store_that_serves_what_its_resource_does_passes_the_boot() {
        let uses = StoreUse {
            view: true,
            delete: true,
            ..StoreUse::default()
        };
        assert_eq!(
            store_problems::<(), Folder>("MediaResource", uses, &table()),
            Vec::<String>::new()
        );
    }

    #[test]
    fn an_edit_page_over_a_store_that_doesnt_update_fails_the_boot_naming_both() {
        let uses = StoreUse {
            edit: true,
            ..StoreUse::default()
        };
        let problems = store_problems::<(), Folder>("MediaResource", uses, &table());
        assert_eq!(problems.len(), 1, "{problems:?}");
        assert!(
            problems[0].starts_with("MediaResource has an Edit page, which its store `")
                && problems[0].contains("Folder` can't serve")
                && problems[0].contains("don't name `update`")
                && problems[0].ends_with("leave the page out with `without_edit_page`"),
            "{}",
            problems[0]
        );
    }

    #[test]
    fn each_page_and_action_names_the_capability_it_needs() {
        let uses = StoreUse {
            view: true,
            create: true,
            edit: true,
            delete: true,
            actions: true,
        };
        let problems = store_problems::<(), Feed>("MediaResource", uses, &TableSpec::default());
        let named: Vec<&str> = problems
            .iter()
            .filter_map(|problem| problem.split("don't name `").nth(1)?.split('`').next())
            .collect();
        assert_eq!(named, ["find", "create", "find", "update", "find", "delete", "find"]);
        assert!(problems.last().is_some_and(|problem| problem.contains("key `path`")));
        assert!(
            problems[0].starts_with("MediaResource has a View page"),
            "{}",
            problems[0]
        );
    }

    #[test]
    fn a_store_that_cant_sort_by_its_key_fails_the_boot() {
        let problems = store_problems::<(), Feed>("MediaResource", StoreUse::default(), &TableSpec::default());
        assert_eq!(problems.len(), 1, "{problems:?}");
        assert!(
            problems[0].starts_with("MediaResource") && problems[0].contains("key `path`"),
            "{}",
            problems[0]
        );
    }

    #[laravel::test]
    async fn a_method_that_the_store_doesnt_name_fails_when_called() {
        assert_eq!(
            Folder
                .find("media/cover.png", &())
                .await
                .unwrap()
                .map(|image| image.size),
            Some(1024)
        );
        let error = Folder
            .update("media/cover.png", None, FormData::new(), &())
            .await
            .unwrap_err();
        assert!(error.to_string().ends_with("Folder` doesn't update"), "{error}");
    }
}
