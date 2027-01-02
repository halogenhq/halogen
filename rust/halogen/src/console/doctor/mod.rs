//! `halogen:doctor`, which checks each resource against its model's table and its policy, and the
//! panel against the defaults that are unsafe outside local development, and lists each panel's
//! plugins, themes and icon sets, as a plugin's issue template asks for them.
//!
//! The inspection of a resource's table runs in the code that `#[halogen::resource]` generates into
//! the host, through laravel-rust's
//! `schema().columns(..)`, `indexes(..)` and `foreign_keys(..)`, and returns an [`Inspection`].
//! The comparison is driver-free: it reads only the presence of columns, their nullability and the
//! indexes, since every engine names its types its own way.

use std::any::TypeId;
use std::sync::Arc;

use laravel::config::app::Environment;
use laravel::config::cache::StoreConfig as CacheStore;
use laravel::config::mail::MailerConfig;
use laravel::config::queue::ConnectionConfig;
use laravel::config::session::Driver;
use laravel::config::workflow::StoreConfig;
use laravel::console::{Console, command};
use laravel::db;
use laravel::model::Model;
use laravel::prelude::*;
use serde::Serialize;

use self::advisories::{Advisories, HalogensAdvisories, Match};
use super::default_order::DefaultOrder;
use crate::PanelUser;
use crate::assistant::Assistant;
use crate::contrast;
use crate::form::{Field, TEMPORARY_DIRECTORY, disk};
use crate::panel::{AnyPanel, Panels, unnamed};
use crate::plugin::{PluginSection, Target};
use crate::resource::{BoxFuture, Resource};
use crate::schema;
use crate::table::{PaginationMode, SearchMode};

mod advisories;
pub(crate) mod readiness;

// How many rows a table holds before a page that counts, sorts or searches them all is slow.
const LARGE_TABLE: u64 = 100_000;

const HALOGEN: &str = env!("CARGO_PKG_VERSION");

/// What `halogen:doctor` reads of a resource: its model's table as the database has it, and how the
/// resource reads the table. `#[halogen::resource]` builds it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Inspection {
    /// The model's table.
    pub table: &'static str,
    /// The model's columns.
    pub model_columns: Vec<&'static str>,
    /// The columns that each `#[belongs_to]` and `#[morph_to]` relation of the model is looked up by
    /// (see [`relation_keys`]).
    pub relation_keys: Vec<Vec<&'static str>>,
    /// A nested resource's column that holds its parent record's key, which every query of its list
    /// filters by, so an index serves its sorts after that column.
    pub parent_key: Option<&'static str>,
    /// A tenant-owned resource's column that holds the record's tenant, which every query of its list
    /// and every check of its `unique()` fields filters by, so an index serves its sorts after that
    /// column and a unique index on the column with it enforces each `unique()`.
    pub tenant_key: Option<&'static str>,
    /// The table's columns, none when the table doesn't exist.
    pub columns: Vec<DatabaseColumn>,
    /// The table's indexes, with its primary key.
    pub indexes: Vec<DatabaseIndex>,
    /// The order that the list opens in, or none when no index can hold it.
    pub default_order: Option<DefaultOrder>,
    /// The columns of each of the table's foreign keys.
    pub foreign_keys: Vec<Vec<String>>,
    /// How the resource's list pages through the rows.
    pub pagination: PaginationMode,
    /// Whether the pages receive only the columns that the resource shows, rather than whole records
    /// (`without_projection`).
    pub is_projected: bool,
    /// Each ability of the resource, such as `view_any`, with the policy method that decides it.
    pub policy: Vec<(&'static str, String)>,
}

/// A column of a table, as the database reports it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DatabaseColumn {
    /// The column's name.
    pub name: String,
    /// Whether the column allows `NULL`.
    pub nullable: bool,
    /// How many characters the column holds, for a text column with a limit.
    pub max_length: Option<u64>,
}

/// The limit of a text column from its type as the database names it, such as 255 for `varchar(255)`.
pub fn text_limit(type_name: &str) -> Option<u64> {
    let (name, length) = type_name.split_once('(')?;
    name.contains("char")
        .then(|| length.strip_suffix(')')?.parse().ok())
        .flatten()
}

/// An index of a table, as the database reports it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DatabaseIndex {
    /// The indexed columns, in order.
    pub columns: Vec<String>,
    /// Whether the index allows each value once: a unique index or the primary key.
    pub unique: bool,
}

/// The columns of each `#[belongs_to]` and `#[morph_to]` relation of `M`: a key, after its type for a
/// morph, in the order of the model's fields.
pub fn relation_keys<M: Model>() -> Vec<Vec<&'static str>> {
    let mut keys: Vec<(&str, Vec<&str>)> = Vec::new();
    for column in M::META.columns {
        for relation in column.relations {
            match keys.iter_mut().find(|(name, _)| name == relation) {
                Some((_, columns)) => columns.push(column.name),
                None => keys.push((relation, vec![column.name])),
            }
        }
    }
    keys.into_iter().map(|(_, columns)| columns).collect()
}

impl Inspection {
    fn has_column(&self, name: &str) -> bool {
        self.columns.iter().any(|column| column.name == name)
    }

    /// Whether an index starts with `columns`, in any order, so that a lookup by them uses it.
    fn leads_an_index(&self, columns: &[String]) -> bool {
        self.indexes.iter().any(|index| {
            index
                .columns
                .get(..columns.len())
                .is_some_and(|lead| columns.iter().all(|column| lead.contains(column)))
        })
    }

    /// The columns that every query of the list filters by equality: the parent's key and the
    /// tenant's.
    fn scope(&self) -> Vec<&str> {
        self.parent_key.into_iter().chain(self.tenant_key).collect()
    }

    /// Whether an index starts with the columns of the list's [`scope`](Self::scope), in any order,
    /// then `column`, so that a sort of the list by `column` reads it in order.
    fn sorts_by_an_index(&self, column: &str) -> bool {
        let scope = self.scope();
        self.indexes.iter().any(|index| {
            index.columns.len() > scope.len()
                && scope
                    .iter()
                    .all(|key| index.columns[..scope.len()].iter().any(|indexed| indexed == key))
                && index.columns[scope.len()] == column
        })
    }

    /// Whether a unique index holds `column` alone, or with the tenant's column, which the tenant's
    /// `unique()` checks it with.
    fn has_unique_index(&self, column: &str) -> bool {
        self.indexes.iter().any(|index| {
            index.unique
                && match (self.tenant_key, index.columns.as_slice()) {
                    (_, [only]) => only == column,
                    (Some(tenant), [first, second]) => {
                        (first == tenant && second == column) || (first == column && second == tenant)
                    }
                    _ => false,
                }
        })
    }

    /// The problems of the resource whose form has `fields`.
    pub(crate) fn findings(&self, fields: &[&Field]) -> Vec<Finding> {
        let name = self.table;
        if self.columns.is_empty() {
            return vec![Finding::Blocker(format!(
                "The table `{name}` doesn't exist: run its migration."
            ))];
        }
        let mut findings = Vec::new();
        for column in self.model_columns.iter().filter(|column| !self.has_column(column)) {
            findings.push(Finding::Blocker(format!(
                "`{name}.{column}` is missing, which the model reads."
            )));
        }
        for field in fields.iter().filter(|field| self.model_columns.contains(&field.name())) {
            let column = field.name();
            let Some(stored) = self.columns.iter().find(|stored| stored.name == column) else {
                continue;
            };
            match (field.is_nullable(), stored.nullable) {
                (true, false) => findings.push(Finding::Advice(format!(
                    "`{name}.{column}` is `NOT NULL`, but the model's field is an `Option`, so a save without a value fails."
                ))),
                (false, true) => findings.push(Finding::Advice(format!(
                    "`{name}.{column}` allows `NULL`, but the model's field isn't an `Option`, so a record with none fails to load."
                ))),
                _ => {}
            }
            if let Some(limit) = stored.max_length.filter(|_| field.takes_any_length()) {
                findings.push(Finding::Advice(format!(
                    "`{name}.{column}` holds {limit} characters, but its field has no `max_length()`, so a save with a longer text fails."
                )));
            }
            // A composite unique index, such as one on `(user_id, slug)`, allows the same value twice,
            // so only an index on the column alone, or with the tenant's column that a tenant-owned
            // resource's check adds, enforces a `.unique()`. A `unique_in` checks another table's column.
            if field.is_unique() && !field.is_unique_where() && !field.has_unique_in() && !self.has_unique_index(column)
            {
                findings.push(Finding::Advice(match self.tenant_key {
                    Some(tenant) => format!(
                        "`{name}.{column}` is `.unique()` with no unique index on it alone or on `({tenant}, {column})`, so two saves at once can both pass the check."
                    ),
                    None => format!(
                        "`{name}.{column}` is `.unique()` with no unique index on it alone, so two saves at once can both pass the check."
                    ),
                }));
            }
        }
        if !self.is_projected {
            findings.push(Finding::Choice(
                "`without_projection` sends the pages whole records, every column a user may not see included."
                    .to_owned(),
            ));
        }
        findings
    }

    /// What the many rows of a large table make slow in the resource's list, `table`. It is advice, which counts as no
    /// problem, since the rows alone bring it.
    ///
    /// `translatable` columns sort by a locale's text, which no index on the column holds.
    fn growth(&self, table: &schema::Table, translatable: &[&str]) -> Vec<String> {
        let name = self.table;
        let mut advice = Vec::new();
        let mut keys: Vec<Vec<String>> = self.foreign_keys.clone();
        for key in &self.relation_keys {
            let key: Vec<String> = key.iter().map(|column| (*column).to_owned()).collect();
            if !keys.contains(&key) {
                keys.push(key);
            }
        }
        for key in keys.iter().filter(|key| !self.leads_an_index(key)) {
            advice.push(format!(
                "`{name}.{}` is a relation's key with no index, which its relation managers, filters, counts and cascades look up.",
                key.join(", ")
            ));
        }
        let own = |column: &&str| self.model_columns.contains(column);
        let mut sorts: Vec<&str> = table
            .columns
            .iter()
            .filter(|column| column.sortable)
            .map(|column| column.name.as_str())
            .collect();
        if let Some(sort) = &table.default_sort
            && !sorts.contains(&sort.column.as_str())
        {
            sorts.push(&sort.column);
        }
        let scope = self.scope();
        for column in sorts
            .into_iter()
            .filter(own)
            .filter(|column| !translatable.contains(column))
            .filter(|column| !self.sorts_by_an_index(column))
        {
            advice.push(match scope.as_slice() {
                [] => format!("`{name}.{column}` sorts the list with no index, so each sort reads the whole table."),
                scope => format!(
                    "`{name}.{column}` sorts the list with no index on it after `{}`, so each sort reads the whole table.",
                    scope.join("`, `")
                ),
            });
        }
        // An order that an index holds in part still sorts the rows that tie on what it holds.
        if let Some(index) = self
            .default_order
            .as_ref()
            .and_then(|order| order.missing_index(&scope))
        {
            advice.push(format!(
                "`{name}` holds 100,000 rows or more with no index in the list's default order, so each page sorts the rows it matches: index `({index})`."
            ));
        }
        // A search for a part of a value reads every row whatever the column's B-tree index.
        if table.search_mode == SearchMode::Contains {
            let searched = table.columns.iter().filter(|column| column.searchable);
            for column in searched.map(|column| column.name.as_str()) {
                if self.model_columns.contains(&column) {
                    advice.push(format!(
                        "`{name}.{column}` is searched in 100,000 rows or more, each of which a search reads: choose a `search_mode()` that reads an index."
                    ));
                }
            }
        }
        if self.pagination == PaginationMode::Default && table.count_limit.is_none() {
            advice.push(format!(
                "`{name}` holds 100,000 rows or more, which each page of the list counts: `count_limit()` bounds the count, and `simple_paginate()` and `cursor_paginate()` skip it."
            ));
        }
        advice
    }
}

/// One thing that `halogen:doctor` found, whose text alone the report holds.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(untagged)]
pub(crate) enum Finding {
    /// The panel can't serve while it lasts, such as a missing table: the readiness route answers `503`.
    Blocker(String),
    /// The panel serves with it, such as a missing unique index.
    Advice(String),
    /// What the application's code states on purpose, such as `without_projection`. It counts as no problem.
    Choice(String),
}

impl Finding {
    fn text(&self) -> &str {
        match self {
            Self::Blocker(text) | Self::Advice(text) | Self::Choice(text) => text,
        }
    }
}

/// What `halogen:doctor` found of a resource.
#[derive(Debug, Serialize)]
struct ResourceReport {
    slug: String,
    policy: Vec<PolicyMethod>,
    findings: Vec<Finding>,
    /// What its many rows make slow, which is advice and counts as no problem.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    growth: Vec<String>,
}

/// The policy method that decides one of a resource's abilities.
#[derive(Debug, Serialize)]
struct PolicyMethod {
    ability: &'static str,
    method: String,
}

/// What `halogen:doctor` reads of one of the panel's plugins, which a plugin's issue template asks
/// for first.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct PluginReport {
    /// The plugin's ID, such as `redirects`.
    id: &'static str,
    /// Its type, such as `Redirects`.
    name: &'static str,
    /// Its crate's version, when the plugin says it.
    version: Option<&'static str>,
    /// The schema version that its bundle was built for.
    schema: u32,
    /// Its asset modules.
    asset_modules: Vec<ModuleReport>,
    /// Its config section: `set` when the application's configuration holds it, `none` for a plugin
    /// without settings, and `default` for a panel that registered it without the configuration.
    config_section: &'static str,
    /// The directory's advisories that name its version, with `--advisories`.
    #[serde(skip_serializing_if = "Option::is_none")]
    advisories: Option<Vec<Match>>,
}

/// One of a plugin's asset modules, and the renderer whose panels load it.
#[derive(Debug, Serialize)]
struct ModuleReport {
    /// Its URL, or its namespace and path, such as `redirects/redirects.js`.
    module: String,
    /// The [`Renderer::ID`](crate::Renderer::ID) of the renderer that it is written for, or none for
    /// custom elements, which every renderer hosts.
    renderer: Option<&'static str>,
}

/// One of the panel's theme presets.
#[derive(Debug, Serialize)]
struct ThemeReport {
    /// The theme's ID, such as `soft-theme`.
    id: &'static str,
    /// The version of the theme contract that it targets.
    contract: u32,
}

/// One of the panel's icon sets.
#[derive(Debug, Serialize)]
struct IconSetReport {
    /// The set's ID, such as `phosphor-icons`.
    id: &'static str,
}

/// What `halogen:doctor` found: the panel's problems and each resource's, the panel's plugins,
/// themes and icon sets, and the words that its locales read in English.
#[derive(Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Report {
    #[serde(rename = "findings")]
    panel: Vec<Finding>,
    plugins: Vec<PluginReport>,
    themes: Vec<ThemeReport>,
    icon_sets: Vec<IconSetReport>,
    /// The pairs of tokens that the panel's stylesheets and colors leave hard to read. It may mean to, so each counts as
    /// no problem.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    contrast: Vec<String>,
    resources: Vec<ResourceReport>,
    /// What runs its `authorize` without the panel's `authorize_with` hooks, for want of an `OWNER`. It may mean to, so
    /// it counts as no problem.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    unnamed: Vec<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    untranslated: Vec<LocaleReport>,
}

/// The words that one of the panel's locales reads in English, which the application's `lang` file of the locale
/// lacks. They are advice, which counts as no problem.
#[derive(Debug, Serialize)]
struct LocaleReport {
    locale: String,
    words: Vec<String>,
}

impl Report {
    /// What keeps the panel from serving, of its own and of its resources.
    fn blockers(&self) -> Vec<String> {
        self.resources
            .iter()
            .flat_map(|resource| &resource.findings)
            .chain(&self.panel)
            .filter(|finding| matches!(finding, Finding::Blocker(_)))
            .map(|finding| finding.text().to_owned())
            .collect()
    }

    fn count(&self) -> usize {
        self.resources
            .iter()
            .flat_map(|resource| &resource.findings)
            .chain(&self.panel)
            .filter(|finding| !matches!(finding, Finding::Choice(_)))
            .count()
            + self
                .plugins
                .iter()
                .flat_map(|plugin| &plugin.advisories)
                .map(Vec::len)
                .sum::<usize>()
    }
}

type BoxCheckup = Arc<dyn Fn() -> BoxFuture<'static, Report> + Send + Sync>;

/// The checkup of the panel, which the panel registers for `halogen:doctor`.
#[derive(Clone)]
pub(crate) struct PanelDoctor(BoxCheckup);

impl PanelDoctor {
    pub(crate) fn of<U: PanelUser>(panel: &Arc<AnyPanel<U>>) -> Self {
        let panel = Arc::clone(panel);
        Self(Arc::new(move || {
            let panel = Arc::clone(&panel);
            Box::pin(async move {
                let mut report = checkup(&panel, Depth::Doctor).await?;
                let misfilled = panel.localization.translator.misfilled();
                report.panel.extend(misfilled.into_iter().map(Finding::Advice));
                report.contrast = contrast::of_panel(&panel);
                report.untranslated = panel
                    .untranslated()
                    .into_iter()
                    .map(|(locale, words)| LocaleReport { locale, words })
                    .collect();
                Ok(report)
            })
        }))
    }
}

// What a readiness probe asks is whether the panel can serve, which no count of rows tells.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Depth {
    Readiness,
    Doctor,
}

async fn checkup<U: PanelUser>(panel: &AnyPanel<U>, depth: Depth) -> laravel::Result<Report> {
    let mut report = Report {
        panel: panel_findings(panel).await,
        plugins: plugins(panel),
        themes: themes(panel),
        icon_sets: icon_sets(panel),
        contrast: Vec::new(),
        resources: Vec::new(),
        unnamed: unnamed(panel),
        untranslated: Vec::new(),
    };
    for resource in &panel.resources {
        report.resources.push(resource_report(resource.as_ref(), depth).await?);
    }
    Ok(report)
}

async fn resource_report<U>(resource: &dyn Resource<U>, depth: Depth) -> laravel::Result<ResourceReport> {
    let schema = resource.schema().declared();
    let (policy, findings, growth) = match resource.schema().doctor() {
        Some(inspection) => {
            let inspection = inspection.await?;
            let translatable = resource.schema().translatable_names();
            let findings = inspection.findings(&resource.schema().form_fields());
            let mut growth = match depth {
                Depth::Doctor if !inspection.columns.is_empty() => inspection.growth(&schema.table, &translatable),
                _ => Vec::new(),
            };
            if !growth.is_empty() && !resource.schema().holds_rows(LARGE_TABLE).await? {
                growth.clear();
            }
            (inspection.policy, findings, growth)
        }
        None => (Vec::new(), Vec::new(), Vec::new()),
    };
    Ok(ResourceReport {
        slug: schema.slug,
        policy: policy
            .into_iter()
            .map(|(ability, method)| PolicyMethod { ability, method })
            .collect(),
        findings,
        growth,
    })
}

/// The panel's plugins, in the order they registered, each with the asset modules that it added.
fn plugins<U>(panel: &AnyPanel<U>) -> Vec<PluginReport> {
    panel
        .installed_plugins
        .iter()
        .map(|plugin| PluginReport {
            id: plugin.id,
            name: plugin.name,
            version: plugin.version,
            schema: plugin.schema,
            asset_modules: panel
                .assets
                .modules
                .iter()
                .filter(|module| module.plugin == Some(plugin.id))
                .map(|module| ModuleReport {
                    module: module.name(),
                    renderer: match module.target {
                        Target::Renderer { id, .. } => Some(id),
                        Target::CustomElements => None,
                    },
                })
                .collect(),
            config_section: match plugin.section {
                PluginSection::Set => "set",
                PluginSection::NoSettings => "none",
                PluginSection::Default => "default",
            },
            advisories: None,
        })
        .collect()
}

/// The panel's theme presets, in the order that it layers them.
fn themes<U>(panel: &AnyPanel<U>) -> Vec<ThemeReport> {
    panel
        .branding
        .presets
        .iter()
        .map(|preset| ThemeReport {
            id: preset.id,
            contract: preset.contract,
        })
        .collect()
}

/// The panel's icon sets, in the order that it layers them.
fn icon_sets<U>(panel: &AnyPanel<U>) -> Vec<IconSetReport> {
    panel
        .branding
        .icon_sets
        .iter()
        .map(|set| IconSetReport { id: set.id })
        .collect()
}

/// The application's settings that break the panel once people use it.
fn production_findings<U: PanelUser>(panel: &AnyPanel<U>) -> Vec<Finding> {
    let config = laravel::config();
    let (cache, mail, url) = (&config.cache, &config.mail, &config.app.url);
    let sends_mail = panel.auth.password_reset.is_some()
        || panel.auth.verification.is_some()
        || panel
            .features
            .discussions
            .as_ref()
            .is_some_and(|discussions| discussions.mail.is_some())
        || panel.auth.email_change.is_some()
        || panel
            .auth
            .multi_factor_authentication
            .as_ref()
            .is_some_and(|multi_factor| multi_factor.email.is_some());
    let mut findings = Vec::new();
    if config.app.debug {
        findings.push(Finding::Advice(
            "`APP_DEBUG` is on, so an error shows its details to whoever meets it: set it to `false`.".to_owned(),
        ));
    }
    if matches!(cache.stores.get(&cache.default), Some(CacheStore::Discard)) {
        findings.push(Finding::Advice(format!(
            "The default cache store `{}` keeps nothing, so no login is throttled, and a queued action says \
             that it didn't run: set `CACHE_STORE` to a store that the servers share, such as `database`.",
            cache.default
        )));
    }
    if sends_mail && matches!(mail.mailers.get(&mail.default), Some(MailerConfig::Log)) {
        findings.push(Finding::Advice(format!(
            "The default mailer `{}` sends nothing, so nobody gets the panel's emails: set `MAIL_MAILER` to one that \
             delivers.",
            mail.default
        )));
    }
    if (panel.ai.mcp.is_some() || panel.ai.oauth.is_some()) && !url.starts_with("https://") {
        findings.push(Finding::Advice(format!(
            "`APP_URL` is `{url}`, and apps connect to the panel's servers at that address alone: set it to the \
             public one, with `https`."
        )));
    }
    if panel.http.broadcasting && !crate::broadcast::is_connected(panel) {
        findings.push(Finding::Advice(format!(
            "`broadcasting()` is on, and the default broadcast connection `{}` names no Reverb server, so lists poll \
             and no page gets a broadcast notification: set `BROADCAST_CONNECTION=reverb` and the `REVERB_*` settings.",
            config.broadcasting.default
        )));
    }
    findings
}

/// The panel's defaults that are unsafe outside development, `local` and `testing`, the tables of
/// notifications, saved views, dashboard layouts and imports that the database lacks, and the files
/// disk that the panel can't write to.
async fn panel_findings<U: PanelUser>(panel: &AnyPanel<U>) -> Vec<Finding> {
    let config = laravel::config();
    let mut findings = Vec::new();
    let is_development = matches!(config.app.env, Environment::Local | Environment::Testing);
    if panel.access.admits_any_user && !is_development {
        findings.push(Finding::Choice(
            "The panel lets in every signed-in user (`any_user`): give it a policy method such as `AdminPolicy::view_panel`."
                .to_owned()));
    }
    if !panel.auth.encrypt_history {
        findings.push(Finding::Choice(
            "`without_history_encryption` lets a browser's history restore the pages a user saw after they log out."
                .to_owned(),
        ));
    }
    if panel.files.allows_public_disk {
        findings.push(Finding::Choice(
            "`allow_public_files_disk` lets anyone with a link download the uploads, exports, failed import rows and actions' files."
                .to_owned(),
        ));
    }
    let queue = &config.queue;
    if !is_development && matches!(queue.connections.get(&queue.default), Some(ConnectionConfig::Sync)) {
        findings.push(Finding::Advice(format!(
            "The default queue `{}` is `sync`, so queued actions, exports, imports and notifications run inside the \
             request.",
            queue.default
        )));
    }
    if !is_development {
        findings.extend(production_findings(panel));
    }
    if !is_development && config.session.driver == Driver::Cookie {
        findings.push(Finding::Advice(
            "The sessions live in a cookie, which browsers keep only up to 4 KB, so what a write flashes can be lost, \
             such as a conflict's values: set `SESSION_DRIVER` to a server-side store, such as `database`."
                .to_owned(),
        ));
    }
    let wordless = panel.localization.translator.wordless(&panel.localization.locale);
    findings.extend(wordless.into_iter().map(Finding::Advice));
    if config.inertia.ssr
        && panel
            .server_rendering()
            .is_some_and(|rendering| !rendering.is_written())
    {
        findings.push(Finding::Advice(
            "`bootstrap/ssr` lacks this build's pages, which `ssr()` renders on the server, so the browser draws them: \
             run `halogen:ssr`, then start its server again."
                .to_owned()));
    }
    if let Some(store) = &panel.notifications.database {
        match store.has_table().await {
            Ok(true) => {}
            Ok(false) => findings.push(Finding::Blocker(
                "The database has no table of notifications, which the bell reads: run `halogen:install \
                 --notifications` and migrate."
                    .to_owned(),
            )),
            Err(error) => findings.push(failed("The table of notifications can't be read", &error)),
        }
    }
    if let Some(tokens) = &panel.ai.access_tokens {
        match tokens.has_table().await {
            Ok(true) => {}
            Ok(false) => findings.push(Finding::Blocker(
                "The database has no table of personal access tokens, which the MCP server checks: run \
                 `halogen:install --ai` and migrate."
                    .to_owned(),
            )),
            Err(error) => findings.push(failed("The table of personal access tokens can't be read", &error)),
        }
    }
    if let Some(problem) = panel.ai.assistant.as_ref().and_then(Assistant::provider_problem) {
        findings.push(Finding::Advice(format!("{problem}.")));
    }
    if reaches_nothing(panel) {
        findings.push(Finding::Advice(
            "Every resource of the panel is closed to AI, so the assistant and MCP clients read no record: return \
             `AiAccess::read()` from the `ai` of each resource that they may read, or open all of them with \
             `resources_with(|_, additions| additions.open_to_ai())`."
                .to_owned(),
        ));
    }
    for (has_table, what, why) in [
        (
            panel.ai.conversations.as_ref().map(|store| store.has_table()),
            "conversations",
            "the assistant keeps each user's messages in",
        ),
        (
            panel.ai.screens.as_ref().map(|store| store.has_table()),
            "screens",
            "the assistant's saved screens are kept in",
        ),
    ] {
        let Some(has_table) = has_table else {
            continue;
        };
        match has_table.await {
            Ok(true) => {}
            Ok(false) => findings.push(Finding::Blocker(format!(
                "The database has no table of {what}, which {why}: run `halogen:install --assistant` and migrate."
            ))),
            Err(error) => findings.push(failed(&format!("The table of {what} can't be read"), &error)),
        }
    }
    if let Some(store) = &panel.features.saved_views {
        match store.has_table().await {
            Ok(true) => {}
            Ok(false) => findings.push(Finding::Blocker(
                "The database has no table of saved views, which the lists' Views menus read: run `halogen:install \
                 --saved-views` and migrate."
                    .to_owned(),
            )),
            Err(error) => findings.push(failed("The table of saved views can't be read", &error)),
        }
    }
    if let Some(store) = &panel.features.dashboard_layouts {
        match store.has_table().await {
            Ok(true) => {}
            Ok(false) => findings.push(Finding::Blocker(
                "The database has no table of dashboard layouts, which the dashboards read: run `halogen:install \
                 --dashboard-layouts` and migrate."
                    .to_owned(),
            )),
            Err(error) => findings.push(failed("The table of dashboard layouts can't be read", &error)),
        }
    }
    if let Some(log) = &panel.features.activity_log {
        match log.store.has_table().await {
            Ok(true) => match log.store.has_record_title().await {
                Ok(true) => {}
                Ok(false) => findings.push(Finding::Blocker(
                    "The activity log's table has no `record_title` column, so the panel's writes fail: add it with a \
                     migration, as the upgrade guide to 0.8 shows, and run it."
                        .to_owned(),
                )),
                Err(error) => findings.push(failed("The activity log's columns can't be read", &error)),
            },
            Ok(false) => findings.push(Finding::Blocker(
                "The database has no activity log table, which the panel records its writes in: run \
                 `halogen:install --activity-log` and migrate."
                    .to_owned(),
            )),
            Err(error) => findings.push(failed("The activity log's table can't be read", &error)),
        }
    }
    if let Some(discussions) = &panel.features.discussions {
        match discussions.store.has_table().await {
            Ok(true) => match discussions.store.has_answer_columns().await {
                Ok(true) => {}
                Ok(false) => findings.push(Finding::Blocker(
                    "The table of discussion messages lacks `answers_id`, `answer_status` or `answer_read`, so no \
                     discussion opens: add them with a migration, as the upgrade guide to 0.9 shows, and run it."
                        .to_owned(),
                )),
                Err(error) => findings.push(failed("The discussions' columns can't be read", &error)),
            },
            Ok(false) => findings.push(Finding::Blocker(
                "The database has no table of discussion messages, which the discussions keep: run `halogen:install \
                 --discussions` and migrate."
                    .to_owned(),
            )),
            Err(error) => findings.push(failed("The table of discussion messages can't be read", &error)),
        }
    }
    if let Some(mutes) = crate::discussions::mutes::store(panel) {
        match mutes.has_table().await {
            Ok(true) => {}
            Ok(false) => findings.push(Finding::Blocker(
                "The database has no table of muted discussions, which every discussion reads: run `halogen:install \
                 --discussions` and migrate."
                    .to_owned(),
            )),
            Err(error) => findings.push(failed("The table of muted discussions can't be read", &error)),
        }
    }
    findings.extend(search_finding(panel).await);
    findings.extend(import_findings(panel).await);
    if let Err(error) = probe(panel.files.disk.as_deref()).await {
        let disk = panel.files.disk.as_deref().unwrap_or(&config.filesystems.default);
        findings.push(failed(
            &format!("The panel's files disk `{disk}` can't be written to"),
            &error,
        ));
    }
    findings
}

// The error may hold a credential or a host, so the log alone tells it: a report travels to an issue or an agent.
fn failed(what: &str, error: &laravel::Error) -> Finding {
    tracing::warn!(%error, "{what}");
    Finding::Blocker(format!("{what}: the application's log has the error."))
}

// Whether the panel has an assistant or an MCP server that opens no action, and resources that all stay closed to it.
fn reaches_nothing<U: PanelUser>(panel: &AnyPanel<U>) -> bool {
    let assistant = panel.ai.assistant.as_ref().map(|assistant| &assistant.actions);
    let mcp = panel.ai.mcp.as_ref().map(|mcp| &mcp.actions);
    [assistant, mcp].into_iter().flatten().any(|actions| actions.is_empty())
        && !panel.resources.is_empty()
        && !panel
            .resources
            .iter()
            .any(|resource| resource.schema().ai_access().is_open())
}

/// The PostgreSQL extension that the search of the first list to lack it needs, which the other lists share.
async fn search_finding<U: PanelUser>(panel: &AnyPanel<U>) -> Option<Finding> {
    for resource in &panel.resources {
        match resource.schema().lacks_unaccent().await {
            Ok(false) => {}
            Ok(true) => {
                let slug = resource.identity().slug();
                return Some(Finding::Advice(format!(
                    "The search of the `{slug}` list needs PostgreSQL's `unaccent` extension, which the database \
                     lacks: run `CREATE EXTENSION unaccent` in a migration, or ask whoever runs the database to. If \
                     it is there in another schema, add that schema to the connection's `search_path`."
                )));
            }
            Err(error) => return Some(failed("PostgreSQL's extensions can't be read", &error)),
        }
    }
    None
}

/// The tables that the panel's imports need and the database lacks: the `imported_rows` table on
/// the connection of each import's model, a resource's or a relation manager's related model's,
/// said once for each connection, and the tables of the workflows that run the imports, when the
/// default workflow store keeps them in the database.
async fn import_findings<U: PanelUser>(panel: &AnyPanel<U>) -> Vec<Finding> {
    let mut findings = Vec::new();
    let mut checked = Vec::new();
    for (import, connection, has_table) in imports(panel) {
        if checked.contains(&connection) {
            continue;
        }
        checked.push(connection);
        match has_table.await {
            Ok(true) => {}
            Ok(false) => findings.push(Finding::Blocker(format!(
                "The database has no imported_rows table, which {import} records its written rows in: run \
                 `halogen:install --imports` and migrate."
            ))),
            Err(error) => findings.push(failed("The imported_rows table can't be read", &error)),
        }
    }
    if checked.is_empty() {
        return findings;
    }
    let workflow = &laravel::config().workflow;
    let Some(StoreConfig::Database(store)) = workflow.stores.get(&workflow.default) else {
        return findings;
    };
    let connection = match &store.connection {
        Some(name) => db::connection(name),
        None => db::default_connection(),
    };
    let connection = match connection {
        Ok(connection) => connection,
        Err(error) => {
            findings.push(failed("The workflow tables can't be read", &error));
            return findings;
        }
    };
    let tables = [
        &store.runs_table,
        &store.steps_table,
        &store.waits_table,
        &store.resumes_table,
        &store.attributes_table,
    ];
    for table in tables {
        match connection.schema().has_table(table.as_str()).await {
            Ok(true) => {}
            Ok(false) => findings.push(Finding::Blocker(format!(
                "The database has no `{table}` table, which the imports' workflow runs in: run `halogen:install \
                 --imports` and migrate."
            ))),
            Err(error) => findings.push(failed(&format!("The `{table}` table can't be read"), &error)),
        }
    }
    findings
}

/// The panel's imports, its resources' and their relation managers', each as `halogen:doctor` names
/// it, with the connection whose `imported_rows` table records its rows, and the check that the
/// table is there.
fn imports<U: PanelUser>(panel: &AnyPanel<U>) -> Vec<(String, Option<&'static str>, BoxFuture<'_, bool>)> {
    let mut imports = Vec::new();
    for resource in &panel.resources {
        let slug = resource.identity().slug();
        if let Some(own) = resource.imports().filter(|imports| imports.importer().is_some()) {
            imports.push((
                format!("the `{slug}` import"),
                own.imported_rows_connection(),
                own.has_imported_rows_table(),
            ));
        }
        for tab in resource.schema().relation_managers() {
            let manager = tab.manager();
            if manager.importer().is_some() {
                imports.push((
                    format!(
                        "the import of the `{slug}` resource's `{}` relation manager",
                        manager.relationship()
                    ),
                    manager.imported_rows_connection(),
                    manager.has_imported_rows_table(),
                ));
            }
        }
    }
    imports
}

/// Writes a file to the disk `name` and deletes it.
async fn probe(name: Option<&str>) -> laravel::Result<()> {
    let disk = disk(name)?;
    let path = format!("{TEMPORARY_DIRECTORY}/doctor-probe");
    disk.put(&path, Vec::new()).await?;
    disk.delete(&path).await
}

/// Whether `access` is [`any_user`](crate::any_user).
pub(crate) fn is_any_user<U: 'static, F: 'static>() -> bool {
    fn type_of<T: 'static>(_: T) -> TypeId {
        TypeId::of::<T>()
    }
    TypeId::of::<F>() == type_of(crate::any_user::<U>)
}

/// Check each panel: each resource against its model's table, with the policy method of each ability, and the panel's
/// defaults that are unsafe outside local development, and list its plugins, its themes, the colors that are hard to
/// read and the words that each of its locales lacks a translation of. It reports and fails only with `--strict`.
#[command("halogen:doctor")]
pub(crate) async fn doctor(
    panels: Inject<Panels>,
    /// Fetch the advisories of Halogen and of the plugin directory, and warn about each that names an installed version.
    #[arg(long)]
    advisories: bool,
    /// Exit with a failure when there is a problem.
    #[arg(long)]
    strict: bool,
    /// Print the report as JSON on the standard output, rather than for a person.
    #[arg(long)]
    json: bool,
    console: &mut Console,
) -> laravel::Result<u8> {
    let mut checkups = checkups(&panels).await?;
    if advisories {
        checkups.advise(
            HalogensAdvisories::fetch().await?.of(HALOGEN)?,
            &Advisories::fetch().await?,
        );
    }
    if json {
        console.line(serde_json::to_string_pretty(&checkups)?);
    } else {
        print(console, &checkups.panels);
        for advisory in checkups.advisories.iter().flatten() {
            console.warn(advisory.line(&format!("Halogen {HALOGEN}")));
        }
        if checkups.advisories.as_ref().is_some_and(Vec::is_empty) {
            console.line("No advisories name Halogen's version.");
        }
        match checkups.problems {
            0 => console.success("No problems found."),
            1 => console.warn("1 problem found."),
            count => console.warn(format!("{count} problems found.")),
        }
    }
    Ok(u8::from(strict && checkups.problems > 0))
}

#[derive(Serialize)]
struct PanelReport {
    id: &'static str,
    #[serde(flatten)]
    report: Report,
}

/// What `halogen:doctor --json` prints: each panel's report, and how many problems they and
/// Halogen's version have together.
#[derive(Serialize)]
pub(crate) struct Checkups {
    panels: Vec<PanelReport>,
    /// Halogen's advisories that name its version, with `--advisories`.
    #[serde(skip_serializing_if = "Option::is_none")]
    advisories: Option<Vec<Match>>,
    problems: usize,
}

impl Checkups {
    fn advise(&mut self, halogens: Vec<Match>, plugins: &Advisories) {
        for plugin in self.panels.iter_mut().flat_map(|panel| &mut panel.report.plugins) {
            plugin.advisories = Some(plugins.of(plugin.id, plugin.version));
        }
        self.problems = halogens.len() + self.panels.iter().map(|panel| panel.report.count()).sum::<usize>();
        self.advisories = Some(halogens);
    }
}

pub(crate) async fn checkups(panels: &Panels) -> laravel::Result<Checkups> {
    let mut reports = Vec::new();
    for (id, doctor) in panels.doctors() {
        reports.push(PanelReport {
            id,
            report: (doctor.0)().await?,
        });
    }
    Ok(Checkups {
        problems: reports.iter().map(|panel| panel.report.count()).sum(),
        panels: reports,
        advisories: None,
    })
}

/// Prints each panel's report for a person: its problems, its plugins, themes and icon sets, and
/// each resource's abilities and problems.
fn print(console: &mut Console, reports: &[PanelReport]) {
    for PanelReport { id, report } in reports {
        match reports.len() {
            1 => console.info("Panel"),
            _ => console.info(format!("Panel `{id}`")),
        }
        report_findings(console, &report.panel);
        if !report.plugins.is_empty() {
            console.new_line();
            console.info("Plugins");
            console.table(
                ["Plugin", "Version", "Schema", "Asset modules", "Config section"],
                report.plugins.iter().map(plugin_row),
            );
            for plugin in &report.plugins {
                for advisory in plugin.advisories.iter().flatten() {
                    console.warn(advisory.line(&format!(
                        "The `{}` plugin {}",
                        plugin.id,
                        plugin.version.unwrap_or_default()
                    )));
                }
            }
            if report
                .plugins
                .iter()
                .all(|plugin| plugin.advisories.as_ref().is_some_and(Vec::is_empty))
            {
                console.line("No advisories name the plugins' versions.");
            }
        }
        if !report.themes.is_empty() {
            console.new_line();
            console.info("Themes");
            console.table(
                ["Theme", "Theme contract"],
                report
                    .themes
                    .iter()
                    .map(|theme| [theme.id.to_owned(), theme.contract.to_string()]),
            );
        }
        if !report.icon_sets.is_empty() {
            console.new_line();
            console.info("Icon sets");
            console.table(["Icon set"], report.icon_sets.iter().map(|set| [set.id]));
        }
        if !report.contrast.is_empty() {
            console.new_line();
            console.info("Colors that are hard to read");
            for pair in &report.contrast {
                console.line(pair);
            }
        }
        for resource in &report.resources {
            console.new_line();
            console.info(format!("Resource `{}`", resource.slug));
            console.table(
                ["Ability", "Policy method"],
                resource
                    .policy
                    .iter()
                    .map(|policy| [policy.ability, policy.method.as_str()]),
            );
            report_findings(console, &resource.findings);
            if !resource.growth.is_empty() {
                console.info(format!("As `{}` grows", resource.slug));
                for advice in &resource.growth {
                    console.line(advice);
                }
            }
        }
        if !report.unnamed.is_empty() {
            console.new_line();
            console.info("Without an `OWNER`, so `authorize_with` doesn't answer their `authorize`");
            for unnamed in &report.unnamed {
                console.line(unnamed);
            }
        }
        for LocaleReport { locale, words } in &report.untranslated {
            console.new_line();
            console.info(format!(
                "Words without a translation in `lang/{}.json`",
                locale.replace('-', "_")
            ));
            for words in words {
                console.line(words);
            }
        }
        console.new_line();
    }
}

/// A plugin's row of the doctor's table: its ID and type, its version, its schema version, each
/// asset module with its renderer, and its config section.
fn plugin_row(plugin: &PluginReport) -> [String; 5] {
    let modules: Vec<String> = plugin
        .asset_modules
        .iter()
        .map(|module| format!("{} ({})", module.module, module.renderer.unwrap_or("custom elements")))
        .collect();
    [
        format!("{} ({})", plugin.id, plugin.name),
        plugin.version.unwrap_or("-").to_owned(),
        plugin.schema.to_string(),
        if modules.is_empty() {
            "-".to_owned()
        } else {
            modules.join(", ")
        },
        plugin.config_section.to_owned(),
    ]
}

fn report_findings(console: &mut Console, findings: &[Finding]) {
    if findings.is_empty() {
        console.line("No problems found.");
    }
    for finding in findings {
        console.warn(finding.text());
    }
}

#[cfg(test)]
mod tests {
    use laravel::model::{MorphTo, MorphType, model, morph};

    use super::*;
    use crate::form::{FormComponent, TextInput};
    use crate::model_column::fixtures::Post;
    use crate::renderer::Renderer;
    use crate::renderer::fixture::Fixture;
    use crate::table::{Table, TableSpec, TextColumn};
    use crate::testing::FixtureUser;
    use crate::{AssetModule, Panel};

    #[model]
    pub struct Article {
        pub id: i64,
        pub title: String,
    }

    #[morph]
    pub enum Leadable {
        Article(Article),
    }

    #[model]
    pub struct Newsletter {
        pub id: i64,
        pub lead_type: Option<MorphType<Leadable>>,
        pub lead_id: Option<i64>,

        #[morph_to]
        pub lead: MorphTo<Option<Leadable>>,
    }

    fn inspection() -> Inspection {
        let column = |name: &str, nullable| DatabaseColumn {
            name: name.to_owned(),
            nullable,
            max_length: None,
        };
        let index = |columns: &[&str], unique| DatabaseIndex {
            columns: columns.iter().map(|column| (*column).to_owned()).collect(),
            unique,
        };
        Inspection {
            table: "posts",
            model_columns: vec!["id", "user_id", "title", "body"],
            relation_keys: vec![vec!["user_id"]],
            parent_key: None,
            tenant_key: None,
            columns: vec![
                column("id", false),
                column("user_id", false),
                column("title", false),
                column("body", true),
            ],
            indexes: vec![
                index(&["id"], true),
                index(&["user_id", "title"], false),
                index(&["title"], false),
            ],
            default_order: None,
            foreign_keys: vec![vec!["user_id".to_owned()]],
            pagination: PaginationMode::Default,
            is_projected: true,
            policy: vec![("view_any", "PostPolicy::view_any".to_owned())],
        }
    }

    fn findings(inspection: &Inspection, fields: Vec<Field>) -> Vec<String> {
        found(inspection, fields)
            .iter()
            .map(|finding| finding.text().to_owned())
            .collect()
    }

    fn found(inspection: &Inspection, fields: Vec<Field>) -> Vec<Finding> {
        inspection.findings(&fields.iter().collect::<Vec<_>>())
    }

    fn growth(inspection: &Inspection, table: Table<Post>) -> Vec<String> {
        let table = TableSpec::from(table);
        let translatable: Vec<&str> = table.translatable_column_names().collect();
        inspection.growth(&table.to_schema(), &translatable)
    }

    fn sorts(inspection: &Inspection, table: Table<Post>) -> Vec<String> {
        let mut advice = growth(inspection, table);
        advice.retain(|advice| advice.contains(" sorts the list with no index"));
        advice
    }

    fn lookups(inspection: &Inspection) -> Vec<String> {
        let mut advice = growth(inspection, Table::new());
        advice.retain(|advice| advice.contains(" is a relation's key with no index"));
        advice
    }

    fn fields_of(input: impl FormComponent<Post>) -> Vec<Field> {
        Box::new(input).into_spec().fields().into_iter().cloned().collect()
    }

    #[test]
    fn a_table_that_matches_its_resource_has_no_problems() {
        let fields = fields_of(TextInput::new(Post::TITLE));
        assert_eq!(findings(&inspection(), fields), Vec::<String>::new());
    }

    #[test]
    fn a_text_field_over_a_column_with_a_limit_wants_one_too() {
        let mut posts = inspection();
        posts.columns[2].max_length = text_limit("character varying(255)");
        assert_eq!(
            findings(&posts, fields_of(TextInput::new(Post::TITLE))),
            [
                "`posts.title` holds 255 characters, but its field has no `max_length()`, so a save with a longer text fails."
            ]
        );
        for title in [
            TextInput::new(Post::TITLE).max_length(255),
            TextInput::new(Post::TITLE).disabled(),
        ] {
            assert_eq!(findings(&posts, fields_of(title)), Vec::<String>::new());
        }
    }

    #[test]
    fn a_type_tells_a_text_columns_limit() {
        for (type_name, limit) in [
            ("varchar(255)", Some(255)),
            ("character(2)", Some(2)),
            ("character varying", None),
            ("text", None),
            ("numeric(8,2)", None),
        ] {
            assert_eq!(text_limit(type_name), limit, "{type_name}");
        }
    }

    #[test]
    fn a_large_tables_relation_key_wants_a_leading_index() {
        let mut posts = inspection();
        assert_eq!(lookups(&posts), Vec::<String>::new());
        posts.indexes.retain(|index| index.columns[0] != "user_id");
        assert_eq!(findings(&posts, Vec::new()), Vec::<String>::new());
        assert_eq!(
            lookups(&posts),
            [
                "`posts.user_id` is a relation's key with no index, which its relation managers, filters, counts and cascades look up."
            ]
        );
    }

    #[test]
    fn a_morph_is_looked_up_by_its_type_and_its_key() {
        assert_eq!(relation_keys::<Newsletter>(), [vec!["lead_type", "lead_id"]]);
        let mut posts = inspection();
        posts.relation_keys.push(vec!["lead_type", "lead_id"]);
        let index = |columns: [&str; 2]| DatabaseIndex {
            columns: columns.map(str::to_owned).to_vec(),
            unique: false,
        };
        for indexed in [["lead_type", "lead_id"], ["lead_id", "lead_type"]] {
            posts.indexes.push(index(indexed));
            assert_eq!(lookups(&posts), Vec::<String>::new());
            posts.indexes.pop();
        }
        posts.indexes.push(index(["lead_id", "title"]));
        assert_eq!(
            lookups(&posts),
            [
                "`posts.lead_type, lead_id` is a relation's key with no index, which its relation managers, filters, counts and cascades look up."
            ]
        );
    }

    #[test]
    fn missing_columns_nullability_and_unique_are_flagged() {
        let mut posts = inspection();
        posts.columns.retain(|column| column.name != "id");
        posts.columns[1].nullable = true;
        let fields = fields_of(TextInput::new(Post::TITLE).unique());
        let found = findings(&posts, fields);
        assert_eq!(found.len(), 3, "{found:#?}");
        assert!(found[0].starts_with("`posts.id` is missing"));
        assert!(found[1].starts_with("`posts.title` allows `NULL`"));
        assert!(found[2].starts_with("`posts.title` is `.unique()` with no unique index on it alone"));

        // A composite unique index allows the same title twice, once per user.
        let mut composite = inspection();
        composite.indexes.push(DatabaseIndex {
            columns: vec!["user_id".to_owned(), "title".to_owned()],
            unique: true,
        });
        let unique_title = fields_of(TextInput::new(Post::TITLE).unique());
        let found = findings(&composite, unique_title);
        assert_eq!(found.len(), 1, "{found:#?}");
        assert!(found[0].starts_with("`posts.title` is `.unique()` with no unique index on it alone"));

        // A `unique_where` is a partial or composite index's to enforce.
        let mut scoped = fields_of(TextInput::new(Post::BODY).unique()).remove(0);
        scoped.set_unique_where(|rule: ()| rule);
        assert_eq!(findings(&inspection(), vec![scoped]), Vec::<String>::new());
    }

    #[test]
    fn a_nested_resource_sorts_by_an_index_after_its_parent_key() {
        let sorted = || Table::<Post>::new().columns([TextColumn::new(Post::TITLE).sortable()]);
        let mut nested = inspection();
        nested.parent_key = Some("user_id");
        assert_eq!(sorts(&nested, sorted()), Vec::<String>::new());

        // Neither the parent key's own index nor the column's serves both the filter and the sort.
        nested.indexes.retain(|index| index.columns[0] != "user_id");
        nested.indexes.push(DatabaseIndex {
            columns: vec!["user_id".to_owned()],
            unique: false,
        });
        let found = sorts(&nested, sorted());
        assert_eq!(found.len(), 1, "{found:#?}");
        assert!(found[0].starts_with("`posts.title` sorts the list with no index"));
    }

    #[test]
    fn a_translatable_column_sorts_by_a_locales_text_which_no_index_on_it_holds() {
        let mut posts = inspection();
        posts.model_columns.push("headline");
        posts.columns.push(DatabaseColumn {
            name: "headline".to_owned(),
            nullable: true,
            max_length: None,
        });
        let sorted = Table::<Post>::new().columns([TextColumn::new(Post::HEADLINE).translatable().sortable()]);
        assert_eq!(sorts(&posts, sorted), Vec::<String>::new());
    }

    #[test]
    fn a_tenant_owned_resource_sorts_and_checks_unique_values_after_its_tenant_column() {
        let index = |columns: &[&str], unique| DatabaseIndex {
            columns: columns.iter().map(|column| (*column).to_owned()).collect(),
            unique,
        };
        let unique_title = || fields_of(TextInput::new(Post::TITLE).unique());
        let sorted = || Table::<Post>::new().columns([TextColumn::new(Post::TITLE).sortable()]);
        let mut owned = inspection();
        owned.tenant_key = Some("user_id");
        owned.indexes = vec![index(&["id"], true), index(&["user_id", "title"], true)];
        assert_eq!(findings(&owned, unique_title()), Vec::<String>::new());
        assert_eq!(sorts(&owned, sorted()), Vec::<String>::new());

        // The title's own index serves neither the tenant's sort nor its check.
        owned.indexes = vec![
            index(&["id"], true),
            index(&["user_id"], false),
            index(&["title"], false),
        ];
        let found = findings(&owned, unique_title());
        assert_eq!(found.len(), 1, "{found:#?}");
        assert!(
            found[0]
                .starts_with("`posts.title` is `.unique()` with no unique index on it alone or on `(user_id, title)`")
        );
        assert!(
            sorts(&owned, sorted())[0].starts_with("`posts.title` sorts the list with no index on it after `user_id`")
        );

        // A nested resource that a tenant owns sorts after both columns, in either order.
        owned.parent_key = Some("body");
        owned.indexes = vec![index(&["id"], true), index(&["user_id", "body", "title"], false)];
        assert_eq!(sorts(&owned, sorted()), Vec::<String>::new());
        owned.indexes = vec![index(&["id"], true), index(&["user_id", "title"], false)];
        assert!(sorts(&owned, sorted())[0].contains("after `body`, `user_id`"));
    }

    #[test]
    fn whole_records_are_flagged() {
        let mut posts = inspection();
        posts.is_projected = false;
        let found = findings(&posts, Vec::new());
        assert_eq!(found.len(), 1, "{found:#?}");
        assert!(found[0].starts_with("`without_projection`"));
    }

    #[test]
    fn what_many_rows_make_slow_is_advice_until_the_host_answers_it() {
        let mut posts = inspection();
        let searched = || Table::<Post>::new().columns([TextColumn::new(Post::TITLE).searchable()]);
        let found = growth(&posts, searched());
        assert_eq!(found.len(), 2, "{found:#?}");
        assert!(found[0].starts_with("`posts.title` is searched in 100,000 rows or more"));
        assert!(found[1].contains("`count_limit()` bounds the count"));
        let answered = searched().search_mode(SearchMode::Trigram).count_limit(10_000);
        assert_eq!(growth(&posts, answered), Vec::<String>::new());
        posts.pagination = PaginationMode::Cursor;
        assert_eq!(growth(&posts, searched()).len(), 1);
    }

    #[test]
    fn a_missing_table_is_the_only_problem() {
        let mut posts = inspection();
        posts.columns.clear();
        assert_eq!(
            findings(&posts, Vec::new()),
            ["The table `posts` doesn't exist: run its migration."]
        );
    }

    #[test]
    fn only_a_missing_table_or_column_keeps_a_resource_from_serving() {
        let is_ready = |inspection: &Inspection| {
            let findings = found(inspection, fields_of(TextInput::new(Post::TITLE).unique()));
            assert!(!findings.is_empty());
            let resource = ResourceReport {
                slug: "posts".to_owned(),
                policy: Vec::new(),
                findings,
                growth: Vec::new(),
            };
            Report {
                resources: vec![resource],
                ..Report::default()
            }
            .blockers()
            .is_empty()
        };
        let mut posts = inspection();
        posts.is_projected = false;
        posts.columns[2].nullable = true;
        posts.indexes.clear();
        assert!(is_ready(&posts));

        posts.columns.retain(|column| column.name != "body");
        assert!(!is_ready(&posts));
        posts.columns.clear();
        assert!(!is_ready(&posts));
    }

    #[test]
    fn the_panel_knows_any_user() {
        struct User;
        fn check<U: 'static, F: 'static>(_: F) -> bool {
            is_any_user::<U, F>()
        }
        assert!(check::<User, _>(crate::any_user::<User>));
        assert!(!check::<User, _>(|_: &User| true));
    }

    /// A plugin crate's plugin, with a module for the panel's renderer and one of custom elements.
    #[derive(Default)]
    struct Notes;

    impl crate::Plugin<FixtureUser> for Notes {
        const ID: &'static str = "notes";
        const SCHEMA: u32 = crate::schema::VERSION;
        const VERSION: Option<&'static str> = Some("1.2.0");
        type Config = ();

        fn register(&self, panel: Panel<FixtureUser>, _config: &()) -> Panel<FixtureUser> {
            panel
                .asset_module(AssetModule::new(Fixture, "/build/notes.js"))
                .asset_module(AssetModule::new(crate::CustomElements, "/build/notes-elements.js"))
        }
    }

    /// An application's own plugin, which says no version and adds no module.
    #[derive(Default)]
    struct Pins;

    impl crate::Plugin<FixtureUser> for Pins {
        const ID: &'static str = "pins";
        const SCHEMA: u32 = crate::schema::VERSION;
        type Config = ();

        fn register(&self, panel: Panel<FixtureUser>, _config: &()) -> Panel<FixtureUser> {
            panel
        }
    }

    #[test]
    fn the_report_lists_each_plugin_with_its_version_modules_and_section() {
        let panel = Panel::new(crate::any_user::<FixtureUser>)
            .renderer::<Fixture>()
            .asset_module(AssetModule::new(Fixture, "/build/host.js"))
            .plugin::<Notes>()
            .plugin::<Pins>()
            .with_plugins(None);
        let plugins = plugins(&panel);

        assert_eq!(
            serde_json::to_value(&plugins).expect("the report is JSON"),
            serde_json::json!([
                {
                    "id": "notes",
                    "name": "Notes",
                    "version": "1.2.0",
                    "schema": crate::schema::VERSION,
                    "assetModules": [
                        { "module": "/build/notes.js", "renderer": Fixture::ID },
                        { "module": "/build/notes-elements.js", "renderer": null },
                    ],
                    "configSection": "default",
                },
                {
                    "id": "pins",
                    "name": "Pins",
                    "version": null,
                    "schema": crate::schema::VERSION,
                    "assetModules": [],
                    "configSection": "default",
                },
            ])
        );
        assert_eq!(
            plugin_row(&plugins[0]),
            [
                "notes (Notes)".to_owned(),
                "1.2.0".to_owned(),
                crate::schema::VERSION.to_string(),
                format!(
                    "/build/notes.js ({}), /build/notes-elements.js (custom elements)",
                    Fixture::ID
                ),
                "default".to_owned(),
            ]
        );
        assert_eq!(
            plugin_row(&plugins[1])[1..4],
            ["-", &crate::schema::VERSION.to_string(), "-"]
        );
    }

    struct Soft;

    impl crate::Theme for Soft {
        const ID: &'static str = "soft-theme";
        const CONTRACT: u32 = 3;
        const ASSETS: laravel::embed::Embedded = laravel::embed!("tests/support/themes/soft");
    }

    #[test]
    fn the_report_lists_each_theme_with_the_contract_version_it_targets() {
        let panel = Panel::new(crate::any_user::<FixtureUser>)
            .renderer::<Fixture>()
            .theme_preset::<Soft>();
        assert_eq!(
            serde_json::to_value(themes(&panel)).expect("the report is JSON"),
            serde_json::json!([{ "id": "soft-theme", "contract": 3 }])
        );
    }

    struct Marks;

    impl crate::IconSet for Marks {
        const ID: &'static str = "doctor-marks";
        const DRAWINGS: &'static str = r#"{"doctor-marks-anvil": [["path", {"d": "M4 9h16l-4 6H8z"}]]}"#;
        const ICONS: &'static [(crate::schema::IconAlias, crate::schema::Icon)] = &[];
    }

    #[test]
    fn a_choice_that_the_code_states_counts_as_no_problem() {
        let choice = || Finding::Choice("stated".to_owned());
        let report = Report {
            panel: vec![choice(), Finding::Advice("unsafe".to_owned())],
            resources: vec![ResourceReport {
                slug: "posts".to_owned(),
                policy: Vec::new(),
                findings: vec![choice(), Finding::Blocker("missing".to_owned())],
                growth: Vec::new(),
            }],
            ..Report::default()
        };
        assert_eq!(report.count(), 2);
    }

    #[test]
    fn the_report_lists_each_icon_set() {
        let panel = Panel::new(crate::any_user::<FixtureUser>)
            .renderer::<Fixture>()
            .icon_set::<Marks>();
        assert_eq!(
            serde_json::to_value(icon_sets(&panel)).expect("the report is JSON"),
            serde_json::json!([{ "id": "doctor-marks" }])
        );
    }
}
