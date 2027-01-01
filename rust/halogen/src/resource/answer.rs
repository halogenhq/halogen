use std::borrow::Cow;
use std::ops::Deref;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, PoisonError};

use serde::Serialize;

use super::pages::{table_schema_for, without_actions, without_related_filters};
use crate::action::{ActionsAccess, ModalAccess};
use crate::entries::InfolistAccess;
use crate::form::{FieldAccess, FormDefaults};
use crate::hash::content_hash;
use crate::panel::AnyPanel;
use crate::schema;
use crate::table::{TableAccess, TableSpec};
use crate::{PanelUser, Resource, i18n, icon_nodes, tenancy};

/// Tells a form or a table apart from every other that the process builds, for what a request keeps of it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct DeclarationId(u64);

impl DeclarationId {
    pub(crate) fn new() -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        Self(NEXT.fetch_add(1, Ordering::Relaxed))
    }
}

// What a schema reads of its request besides the user: the panel whose actions it shows, the locale that words its
// labels, and what the panel sets for every form.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize)]
struct Surroundings {
    panel: Option<String>,
    locale: String,
    form_defaults: FormDefaults,
    content_locales: Option<schema::FormLocales>,
}

impl Surroundings {
    fn current() -> Self {
        Self {
            panel: crate::panel::current_id(),
            locale: i18n::locale(),
            form_defaults: FormDefaults::current(),
            content_locales: crate::form::translatable::current(),
        }
    }
}

/// Whom a policy answers, on one request: the user or a guest, under the request's tenant.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct Asker {
    surroundings: Surroundings,
    tenant: Option<String>,
    user: Option<String>,
}

impl Asker {
    pub(crate) fn of<U: PanelUser>(user: Option<&U>) -> laravel::Result<Self> {
        Ok(Self {
            surroundings: Surroundings::current(),
            tenant: tenancy::current_segment(),
            // With the attributes that the policies read, which the request itself may have saved.
            user: user
                .map(|user| serde_json::to_string(&(user.auth_id(), user)))
                .transpose()?,
        })
    }
}

/// A resource's table as one user, or a guest, sees it, and the access that says so.
#[derive(Debug)]
pub struct UserTable {
    table: TableSpec,
    access: TableAccess,
}

impl UserTable {
    pub(crate) fn new(declared: &TableSpec, access: TableAccess) -> Self {
        Self {
            table: declared.for_access(&access),
            access,
        }
    }

    /// What the user may see of the table.
    pub fn seen(&self) -> &TableAccess {
        &self.access
    }

    /// The table without the columns `withheld` besides (see [`TableSpec::withholding`]).
    pub fn without(&self, withheld: &[&'static str]) -> Cow<'_, TableSpec> {
        if withheld.is_empty() {
            Cow::Borrowed(&self.table)
        } else {
            Cow::Owned(self.table.clone().withholding(withheld))
        }
    }
}

impl Deref for UserTable {
    type Target = TableSpec;

    fn deref(&self) -> &TableSpec {
        &self.table
    }
}

/// What one request shows of a resource's table, which [`ResourceSchema::table_answer`] finds:
/// everything that [`ResourceSchema::table_schema_for`] depends on beside the resource's declaration,
/// the panel and the locale.
///
/// [`ResourceSchema::table_answer`]: super::ResourceSchema::table_answer
/// [`ResourceSchema::table_schema_for`]: super::ResourceSchema::table_schema_for
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct TableAnswer {
    /// The columns and the writes that the user is kept from.
    pub access: TableAccess,
    /// Whether the policy's `reorder` lets the user put the records in order.
    pub reorderable: bool,
    /// The columns that the panel adds, as the request words them (see
    /// [`Panel::resources_with`](crate::Panel::resources_with)).
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub added_columns: Vec<schema::Column>,
    /// What the user may see and change of the options that the export's dialog asks for, for one who may
    /// export.
    pub export_options: Option<ModalAccess>,
    /// What the user may see and change of the options that the import's dialog asks for, for one who may
    /// import.
    pub import_options: Option<ModalAccess>,
}

/// What one request shows of a resource's schema, which [`ResourceSchema::schema_answer`] finds:
/// everything that [`ResourceSchema::schema_for`] depends on beside the resource's declaration, the
/// panel and the locale. The pages send the schema under a hash of both, so that a browser that has
/// it keeps it.
///
/// [`ResourceSchema::schema_answer`]: super::ResourceSchema::schema_answer
/// [`ResourceSchema::schema_for`]: super::ResourceSchema::schema_for
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct SchemaAnswer {
    /// The resource's path in its panel, under its parent's record when it nests.
    pub slug: String,
    /// The lens whose table the schema has in place of the resource's own.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lens: Option<String>,
    /// The links of the pages above the resource's: its cluster's, its parent's list and record.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub breadcrumbs: Vec<schema::Breadcrumb>,
    /// Whether the panel or the resource opens the records' reads to AI.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub open_to_ai: bool,
    /// The table.
    pub table: TableAnswer,
    /// The modals of the table's actions, or none for a guest, whom the table offers no action.
    pub actions: Option<TableActionsAccess>,
    /// The infolist, for a resource that has one.
    pub infolist: InfolistAccess,
    /// The actions that the panel adds, as the request shows them to the user (see
    /// [`Panel::resources_with`](crate::Panel::resources_with)).
    pub added_actions: super::TableActions,
}

/// What one user may do in the modals of a table's actions.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct TableActionsAccess {
    /// Those of each row's.
    pub record_actions: ActionsAccess,
    /// Those of the table's toolbar.
    pub toolbar_actions: ActionsAccess,
}

/// The revisions of what a resource declares, one for each panel and locale that this process has
/// served it in, since the panel chooses its actions and the locale words its labels.
#[derive(Debug, Default)]
pub struct Revisions(Mutex<Vec<(Surroundings, Arc<str>)>>);

impl Revisions {
    /// The revision in the request's panel and locale: a hash of what `declared` gives, the resource's
    /// schema with every field, column and action, and of the Halogen that writes it.
    pub fn current<T: Serialize>(&self, declared: impl FnOnce() -> T) -> laravel::Result<Arc<str>> {
        let surroundings = Surroundings::current();
        let mut known = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some((_, revision)) = known.iter().find(|(known, _)| *known == surroundings) {
            return Ok(Arc::clone(revision));
        }
        let declared = serde_json::to_vec(&(env!("CARGO_PKG_VERSION"), &surroundings, declared()))?;
        let revision: Arc<str> = content_hash(declared).into();
        known.push((surroundings, Arc::clone(&revision)));
        Ok(revision)
    }
}

/// The form that a page shows: as the user may see it, or that of one record, as it is, which the record locks or
/// whose related records a policy withholds.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub(crate) enum PageForm {
    Seen(Box<FieldAccess>),
    OfRecord(schema::Form),
}

/// What one request shows of a page's schema. The schema is built from the resource's declaration and this alone, with
/// neither the request nor the user, and the browser keeps it under a hash of the two, so two schemas that differ never
/// share a key.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub(crate) struct PageAnswer {
    resource: SchemaAnswer,
    // None for a guest, who has no form.
    form: Option<PageForm>,
    live: Option<PageLive>,
}

// How a page of the panel follows the records' writes.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
struct PageLive {
    broadcasting: bool,
    // Whether the browser hears the writes, so that the list needn't poll.
    connected: bool,
}

impl PageAnswer {
    // `infolist` is what the page's record shows of the infolist, and otherwise it is what every record does.
    pub(crate) async fn of<U: PanelUser>(
        resource: &dyn Resource<U>,
        user: Option<&U>,
        form: Option<PageForm>,
        infolist: Option<InfolistAccess>,
    ) -> laravel::Result<Self> {
        let mut answer = resource.schema().schema_answer(user).await?;
        if let Some(infolist) = infolist {
            answer.infolist = infolist;
        }
        Ok(Self {
            resource: answer,
            form,
            live: None,
        })
    }

    pub(crate) fn in_panel<U: PanelUser>(mut self, panel: &AnyPanel<U>, resource: &dyn Resource<U>) -> Self {
        if let Some(cluster) = resource.identity().cluster() {
            self.resource.breadcrumbs.insert(0, cluster.breadcrumb(panel));
        }
        if resource.navigation().lens().is_some() {
            self.resource.breadcrumbs.push(schema::Breadcrumb {
                title: resource.navigation().navigation_label(),
                url: Some(panel.link(&format!("/{}", resource.identity().slug()))),
            });
        }
        self.live = Some(PageLive {
            broadcasting: panel.http.broadcasting,
            connected: crate::broadcast::is_connected(panel),
        });
        self
    }

    pub(crate) fn key<U>(&self, resource: &dyn Resource<U>) -> laravel::Result<String> {
        let revision = resource.schema().revision()?;
        let answered = serde_json::to_vec(&(&*revision, Surroundings::current(), self))?;
        Ok(format!(
            "halogen.schema.{}.{}",
            self.resource.slug,
            content_hash(answered)
        ))
    }

    // The list's table, without its actions and the records that its filters offer.
    pub(crate) fn table<U>(&self, resource: &dyn Resource<U>) -> schema::Table {
        table_schema_for(resource, &self.resource.table, self.form.is_none())
    }

    // The drawings follow from the schema, so its key leaves them out.
    pub(crate) fn drawn_schema<U>(&self, resource: &dyn Resource<U>) -> schema::Resource {
        let mut schema = self.schema(resource);
        schema.icon_nodes = icon_nodes::of(&schema);
        schema
    }

    pub(crate) fn schema<U>(&self, resource: &dyn Resource<U>) -> schema::Resource {
        let declaration = resource.schema();
        let mut schema = declaration.schema_for(&self.resource);
        schema.form = match &self.form {
            Some(PageForm::Seen(access)) => declaration.form_schema_for(access),
            Some(PageForm::OfRecord(form)) => form.clone(),
            None => schema::Form::default(),
        };
        let table = &mut schema.table;
        let is_guest = self.form.is_none();
        if is_guest || table.read_only {
            without_actions(table);
        }
        if is_guest {
            without_related_filters(table);
        }
        if let Some(live) = self.live {
            table.live = live.broadcasting.then(|| table.live.unwrap_or_default());
            // A live list reloads on the writes it follows rather than on an interval, as a live widget does.
            if live.broadcasting && live.connected {
                table.polling_interval = None;
                table.polling_toggle = false;
            }
        }
        schema
    }
}
