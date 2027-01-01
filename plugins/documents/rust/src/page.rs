use std::collections::{BTreeMap, HashMap};
use std::marker::PhantomData;

use halogen::action::{Actions, BulkActions, DeleteAction};
use halogen::form::TextInput;
use halogen::store::{Capability, RecordStore};
use halogen::table::{
    DateFilter, FilterValue, SelectFilter, SortDirection, SourcePage, SourceQuery, Table, TableSource, TextColumn,
};
use halogen::{Action, ActionDefinition, ActionResult, Icon, Placement};
use laravel::auth::Access;
use laravel::lang;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::actions::{not_sent, on_its_way, open};
use crate::kept::{DocumentSend, KeptDocument, in_tenant};
use crate::{Documents, DocumentsPolicy, DocumentsUser};

/// A kept document as the Documents page lists it.
#[derive(halogen::Row, Serialize, Clone, Debug)]
pub struct DocumentRow {
    #[row(key)]
    pub id: i64,
    pub name: String,
    /// The ID of its document.
    pub document: String,
    /// The document's label, or its ID once the application has it no more.
    pub label: String,
    /// The record's title for a user who may view it, or else its morph name.
    pub record: String,
    /// What kind of record it is, or its key for a user who may not view it.
    pub record_detail: String,
    /// The record's page, for a user who may open it.
    pub record_url: Option<String>,
    pub version: i64,
    /// In bytes.
    pub size: i64,
    pub made_by: Option<String>,
    pub made_at: Timestamp,
    /// The address that the newest email went to.
    pub sent_to: Option<String>,
    pub sent_at: Option<Timestamp>,
    /// Whether the document has an email.
    pub has_email: bool,
}

/// The documents that the plugin keeps for the request's tenant.
pub struct DocumentFiles;

impl DocumentFiles {
    async fn rows<U: DocumentsUser>(kept: Vec<KeptDocument>, user: &U) -> laravel::Result<Vec<DocumentRow>> {
        let plugin = halogen::plugin::<Documents>().await?;
        let ids: Vec<i64> = kept.iter().map(|kept| kept.id).collect();
        // Oldest first, so that the newest email of each is the one that stays.
        let sends = DocumentSend::query()
            .filter(DocumentSend::document_id.is_in(ids))
            .order_by(DocumentSend::id.asc())
            .get()
            .await?;
        let mut sent: HashMap<i64, DocumentSend> = sends.into_iter().map(|send| (send.document_id, send)).collect();
        let mut records: BTreeMap<String, Vec<(usize, Value)>> = BTreeMap::new();
        let mut rows = Vec::with_capacity(kept.len());
        for (at, kept) in kept.into_iter().enumerate() {
            records
                .entry(kept.record_type.clone())
                .or_default()
                .push((at, key_value(&kept.record_key)));
            let document = plugin.document_of(&kept.document);
            let send = sent.remove(&kept.id);
            rows.push(DocumentRow {
                id: kept.id,
                name: kept.name,
                label: document.map_or_else(|| kept.document.clone(), |document| document.label().text()),
                has_email: document.is_some_and(|document| document.has_email()),
                document: kept.document,
                record: kept.record_type,
                record_detail: kept.record_key,
                record_url: None,
                version: kept.version,
                size: kept.size,
                made_by: kept.made_by,
                made_at: kept.created_at,
                sent_at: send.as_ref().map(|send| send.created_at),
                sent_to: send.map(|send| send.recipient),
            });
        }
        for (kind, keyed) in records {
            let (rows_of, keys): (Vec<usize>, Vec<Value>) = keyed.into_iter().unzip();
            let links = halogen::record_links(user, &kind, &keys).await?;
            for (at, link) in rows_of.into_iter().zip(links) {
                if let Some(link) = link {
                    rows[at].record = link.title;
                    rows[at].record_detail = link.model_label;
                    rows[at].record_url = link.url;
                }
            }
        }
        Ok(rows)
    }
}

// As the record's JSON holds the key: a number, unless it reads as none.
fn key_value(key: &str) -> Value {
    key.parse::<i64>().map_or_else(|_| Value::from(key), Value::from)
}

async fn find(key: &str) -> laravel::Result<Option<KeptDocument>> {
    match key.parse::<i64>() {
        Ok(id) => in_tenant().filter(KeptDocument::id.eq(id)).first().await,
        Err(_) => Ok(None),
    }
}

impl<U: DocumentsUser> TableSource<U> for DocumentFiles {
    type Row = DocumentRow;

    const SORTABLE: &'static [&'static str] = &["id", "name"];
    const SEARCHABLE: bool = true;
    const FILTERABLE: &'static [&'static str] = &["document", "made_at"];

    async fn records(&self, query: &SourceQuery, user: &U) -> laravel::Result<SourcePage<DocumentRow>> {
        let mut kept = in_tenant();
        if let Some(search) = &query.search {
            kept = kept.filter(KeptDocument::name.contains(search));
        }
        if let Some(document) = query.filters.get("document").and_then(FilterValue::as_str) {
            kept = kept.filter(KeptDocument::document.eq(document));
        }
        let (from, until) = query.period("made_at");
        if let Some(from) = from {
            kept = kept.filter(KeptDocument::created_at.ge(from));
        }
        if let Some(until) = until {
            kept = kept.filter(KeptDocument::created_at.le(until));
        }
        for &(field, direction) in &query.sort {
            kept = kept.order_by(match (field, direction) {
                ("name", SortDirection::Asc) => KeptDocument::name.asc(),
                ("name", SortDirection::Desc) => KeptDocument::name.desc(),
                (_, SortDirection::Asc) => KeptDocument::id.asc(),
                (_, SortDirection::Desc) => KeptDocument::id.desc(),
            });
        }
        let page = kept.paginate(query.per_page).page(query.page).await?;
        let total = page.total();
        Ok(SourcePage::new(Self::rows(page.into_items(), user).await?).total(total))
    }
}

impl<U: DocumentsUser> RecordStore<U> for DocumentFiles {
    const CAPABILITIES: &'static [Capability] = &[Capability::Find, Capability::Delete, Capability::Exists];

    async fn find(&self, key: &str, user: &U) -> laravel::Result<Option<DocumentRow>> {
        let kept = find(key).await?;
        Ok(Self::rows(kept.into_iter().collect(), user).await?.pop())
    }

    // Whoever may list the documents finds every one of the tenant's, so one that `find` doesn't give is deleted.
    async fn exists(&self, key: &str) -> laravel::Result<bool> {
        Ok(find(key).await?.is_some())
    }

    async fn delete(&self, key: &str, _user: &U) -> laravel::Result<()> {
        match find(key).await? {
            Some(kept) => kept.forget().await,
            None => Err(laravel::abort(404)),
        }
    }
}

// An application may have documents of its own at `documents`.
#[halogen::resource(
    store = DocumentFiles,
    policy = DocumentsPolicy,
    configuration = Placement,
    slug = "generated-documents",
    model_label = "document",
    plural_model_label = "documents",
    navigation_label = "Documents",
    navigation_icon = Icon::Files,
    record_title_attribute = DocumentRow::name,
    without_create_page,
    without_edit_page,
    without_view_page
)]
impl<U: DocumentsUser> halogen::StoreHooks for DocumentResource<U> {
    fn table(table: Table<DocumentRow>) -> Table<DocumentRow> {
        table
            .columns((
                TextColumn::new(DocumentRow::name).label("Name").searchable().sortable(),
                TextColumn::new(DocumentRow::label).label("Document").badge(),
                TextColumn::new(DocumentRow::record)
                    .label("Record")
                    .description_with(|row: &DocumentRow| row.record_detail.clone())
                    .url_with(|row: &DocumentRow| row.record_url.clone()),
                TextColumn::new(DocumentRow::version).label("Version").numeric(0),
                TextColumn::new(DocumentRow::size)
                    .label("Size")
                    .divide_by(1000)
                    .numeric(1)
                    .suffix(" kB")
                    .toggleable_hidden_by_default(),
                TextColumn::new(DocumentRow::made_at)
                    .label("Made")
                    .since()
                    .date_time_tooltip()
                    .description_with(|row: &DocumentRow| row.made_by.clone()),
                TextColumn::new(DocumentRow::sent_to)
                    .label("Last sent to")
                    .placeholder("Not sent")
                    .toggleable(),
                TextColumn::new(DocumentRow::sent_at)
                    .label("Sent")
                    .since()
                    .date_time_tooltip()
                    .toggleable_hidden_by_default(),
            ))
            .filters((
                SelectFilter::new(DocumentRow::document)
                    .label("Document")
                    .options_with(|_user: U| async {
                        let plugin = halogen::plugin::<Documents>().await?;
                        Ok(plugin.names())
                    }),
                DateFilter::new(DocumentRow::made_at).label("Made"),
            ))
            .default_sort(DocumentRow::id, SortDirection::Desc)
            .empty_state_heading("No documents")
            .empty_state_description("A document that the panel keeps comes here once someone opens it.")
            .empty_state_icon(Icon::Files)
            .paginated([25, 50, 100])
    }

    fn record_actions(actions: Actions<Self>) -> Actions<Self> {
        actions
            .add::<OpenKeptDocument<U>>()
            .add::<EmailKeptDocument<U>>()
            .add::<DeleteAction>()
    }

    // A document is a record's own paper, so the page deletes one at a time.
    fn toolbar_actions(actions: BulkActions<Self>) -> BulkActions<Self> {
        actions
    }
}

/// Opens a kept document over the Documents page.
#[derive(Action)]
pub struct OpenKeptDocument<U>(PhantomData<fn() -> U>);

impl<U: DocumentsUser> Action for OpenKeptDocument<U> {
    type Model = DocumentRow;
    type User = U;
    type Input = ();

    fn definition(definition: ActionDefinition<DocumentRow, ()>) -> ActionDefinition<DocumentRow, ()> {
        definition.label("Open").icon(Icon::Eye).openable()
    }

    async fn authorize(user: &U, row: &DocumentRow) -> laravel::Result<Access> {
        Ok(DocumentsPolicy::view(user, row))
    }

    async fn handle(row: &mut DocumentRow, _user: &U, _input: ()) -> laravel::Result<ActionResult> {
        match find(&row.id.to_string()).await? {
            Some(kept) => Ok(open(kept).await),
            None => Err(laravel::abort(404)),
        }
    }
}

/// The address that [`EmailKeptDocument`] sends a kept document to.
#[derive(halogen::Input, Serialize, Deserialize, Clone, Debug)]
pub struct EmailKeptInput {
    pub to: String,
}

/// Emails a kept document again, that version of it, with the application's own words.
#[derive(Action)]
pub struct EmailKeptDocument<U>(PhantomData<fn() -> U>);

impl<U: DocumentsUser> Action for EmailKeptDocument<U> {
    type Model = DocumentRow;
    type User = U;
    type Input = EmailKeptInput;

    fn definition(
        definition: ActionDefinition<DocumentRow, EmailKeptInput>,
    ) -> ActionDefinition<DocumentRow, EmailKeptInput> {
        definition
            .label("Send by email")
            .icon(Icon::Mail)
            .visible_with(|row: &DocumentRow| row.has_email)
            .without_database_transactions()
            .schema((TextInput::new(EmailKeptInput::to)
                .label("Email address")
                .email()
                .required()
                .max_length(255),))
            .fill_with(|row: &DocumentRow, _user: &U| EmailKeptInput {
                to: row.sent_to.clone().unwrap_or_default(),
            })
    }

    async fn authorize(user: &U, _row: &DocumentRow) -> laravel::Result<Access> {
        Ok(DocumentsPolicy::manage(user))
    }

    async fn handle(row: &mut DocumentRow, user: &U, input: EmailKeptInput) -> laravel::Result<ActionResult> {
        let plugin = halogen::plugin::<Documents>().await?;
        let kept = find(&row.id.to_string()).await?;
        let (Some(kept), Some(document)) = (kept, plugin.document_of(&row.document)) else {
            return Err(laravel::abort(404));
        };
        let sent_by = halogen::user_name(user).await?;
        Ok(match document.email(&kept, &input.to, sent_by).await {
            Ok(true) => on_its_way(&input.to)?,
            Ok(false) => ActionResult::danger(lang::get!("The record no longer exists.")),
            Err(error) => not_sent(error),
        })
    }
}
