//! Schema pages: the [`Page`] trait, which `#[halogen::page]` implements, the [`PanelPage`] that it
//! shares with a custom page, and the registered pages that the panel routes to.

use std::any::{Any, TypeId};
use std::future::Future;
use std::marker::PhantomData;

use laravel::auth::Access;
use laravel::pagination::Paginator;
use laravel::routing::Router;
use serde_json::{Map, Value, json};

use crate::action::{ActionResult, Input, PageActions, form_action};
use crate::form::state::live_fields_problem;
use crate::form::{FileRules, Form, FormInput, Operation, StoredFiles, UploadTarget, store_files, upload_rules};
use crate::http::PanelUser;
use crate::http::handlers::{form_action_runs, page_action_runs, pages};
use crate::http::precognition::{HandlePrecognitiveRequests, Precognition};
use crate::navigation::Badge;
use crate::options::HasLabel;
use crate::relation_manager::scoped_query;
use crate::resource::{BoxFuture, Labels, TableQuery};
use crate::schema::{self, Icon, Version, Width};
use crate::table::{Row, SourceQuery, Table, TableSource, source_problems};
use crate::widgets::{TableDefaults, TableWidget, WidgetConfiguration, Widgets, table_page};
use crate::{ModelResource, Panel};

/// A schema page: a page of the panel besides the resources', such as its settings, built from the
/// same fields, entries and layouts as a resource's form, which needs no Node in the host.
///
/// `#[halogen::page]` implements [`Page`] for an `impl` block:
///
/// ```ignore
/// #[derive(halogen::Input, Serialize, Deserialize)]
/// pub struct Profile {
///     pub name: String,
///     pub email: String,
/// }
///
/// #[halogen::page(slug = "profile", policy = AdminPolicy::view_panel, navigation_icon = Icon::UserCog)]
/// impl ProfilePage {
///     fn components(form: Form<Profile>) -> Form<Profile> {
///         form.components((TextInput::new(Profile::name).required(), TextEntry::new(Profile::email)))
///     }
///
///     async fn mount(user: &User) -> laravel::Result<Profile> {
///         Ok(Profile { name: user.name.clone(), email: user.email.clone() })
///     }
///
///     async fn submit(user: &User, profile: Profile) -> laravel::Result<ActionResult> {
///         user.clone().update().name(profile.name).await?;
///         Ok(ActionResult::none())
///     }
/// }
///
/// Panel::new(AdminPolicy::view_panel).page::<ProfilePage>()
/// ```
///
/// The page lives at `{panel}/{slug}`, renders as `Halogen/Pages/Show` inside the panel's layout and
/// has an item in the sidebar. Its form is typed by its data, a struct that derives
/// [`Input`](crate::Input): `mount` fills it, and `submit` receives it validated by the fields' rules.
/// A page without `mount` starts from its fields' defaults, and one without `submit` shows its form
/// read-only, as does one whose `authorize_submit` denies the user, under the denial's message. A
/// singular resource, such as the user's own profile or an application's settings, is a page whose
/// `mount` reads the record and whose `submit` writes it.
///
/// Its heading may follow the user and the data ([`title`](Self::title),
/// [`subheading`](Self::subheading)), widgets show above and below its content, and a table under its
/// form, of a resource's records or a [`TableSource`]'s rows ([`table`](Self::table)).
/// [`url`](Self::url) is its typed URL.
#[diagnostic::on_unimplemented(
    message = "`{Self}` isn't a panel page",
    label = "no `impl halogen::Page` for this type",
    note = "add `#[halogen::page(slug = \"..\", policy = ..)]` to an `impl {Self}` block with `fn components`"
)]
pub trait Page: PanelPage {
    /// What the page's form holds: a struct that derives `halogen::Input`, or `()` for a page without
    /// fields.
    type Data: Input;

    /// The page's heading and the title of its browser tab.
    const TITLE: &'static str;

    /// The label of its sidebar item, its title unless set.
    const NAVIGATION_LABEL: &'static str = Self::TITLE;

    /// The icon of its sidebar item, if any.
    const NAVIGATION_ICON: Option<Icon> = None;

    /// The [`NavigationGroup`](crate::NavigationGroup) of its item, such as `Some(&Desk::Newsroom)`, a
    /// value of the host's type of groups, which [`HasLabel`] names.
    const NAVIGATION_GROUP: Option<&'static (dyn HasLabel + Sync)> = None;

    /// Its item's place in its group, lowest first.
    const NAVIGATION_SORT: Option<i32> = None;

    /// Whether the sidebar has an item for the page.
    const SHOULD_REGISTER_NAVIGATION: bool = true;

    /// Whether the page submits its form, to [`submit`](Self::submit).
    const HAS_SUBMIT: bool = false;

    /// How wide the page's content is at most, as in `max_content_width = Width::Full` on
    /// `#[halogen::page]`, or the panel's [`max_content_width`](crate::Panel::max_content_width).
    const MAX_CONTENT_WIDTH: Option<Width> = None;

    /// Whether `user` may open the page, usually through a policy method. A user it denies neither
    /// sees the page's item nor may open or submit the page, which is a `403` with the denial's message.
    fn authorize(user: &Self::User) -> impl Future<Output = laravel::Result<Access>> + Send;

    /// The page's form, built on `form`, as a resource's `form` builds on the form it is given.
    fn components(form: Form<Self::Data>) -> Form<Self::Data>;

    /// The data that the form starts from for `user`. `None`, by default, starts it from its fields'
    /// defaults.
    fn mount(user: &Self::User) -> impl Future<Output = laravel::Result<Option<Self::Data>>> + Send {
        let _ = user;
        async { Ok(None) }
    }

    /// The badge of its item for `user`, such as a count, which loads after the page: `None`, by
    /// default, for no badge, or a future of the badge, which may still find none:
    ///
    /// ```ignore
    /// fn navigation_badge(user: &User) -> Option<impl Future<Output = laravel::Result<Option<Badge>>> + Send> {
    ///     Some(async move { Ok(Some(Badge::new(count(user).await?))) })
    /// }
    /// ```
    fn navigation_badge(user: &Self::User) -> Option<impl Future<Output = laravel::Result<Option<Badge>>> + Send> {
        let _ = user;
        None::<std::future::Ready<laravel::Result<Option<Badge>>>>
    }

    /// The actions in the page's header, built on `actions`: `actions.add::<RegenerateApiToken>()`,
    /// where `RegenerateApiToken` implements [`PageAction<Self>`](crate::action::PageAction). None by default.
    fn header_actions(actions: PageActions<Self>) -> PageActions<Self>
    where
        Self: Sized,
    {
        actions
    }

    /// Handles the form's validated `data`: the toast that the result names, or else "Saved.", and the
    /// page it leads to, or else the page itself. A client error such as `laravel::abort_with(409, "..")`
    /// shows its message as a danger toast, and the form keeps what the user typed. It runs in the
    /// panel's database transaction when the panel has one (see [`PanelPage::transaction`]).
    fn submit(user: &Self::User, data: Self::Data) -> impl Future<Output = laravel::Result<ActionResult>> + Send {
        let _ = (user, data);
        async { Err(laravel::abort(405)) }
    }

    /// Whether `user`, who may open the page, may also submit its form. A user it denies sees the
    /// form read-only, without its submit button, under the denial's message, and a submit of theirs
    /// is a `403` with that message. Every user who may open the page may submit it by default.
    fn authorize_submit(user: &Self::User) -> impl Future<Output = laravel::Result<Access>> + Send {
        let _ = user;
        async { Ok(Access::allow()) }
    }

    /// The page's heading and the title of its browser tab for `user`, with the data that `mount`
    /// gave, when it gave some: its [`TITLE`](Self::TITLE) by default.
    fn title(user: &Self::User, data: Option<&Self::Data>) -> String {
        let _ = (user, data);
        Self::TITLE.to_owned()
    }

    /// The line under the page's heading for `user`, with the data that `mount` gave: none by default.
    fn subheading(user: &Self::User, data: Option<&Self::Data>) -> Option<String> {
        let _ = (user, data);
        None
    }

    /// The widgets above the page's content, built on `widgets` as a dashboard's are:
    /// `widgets.add::<NextMeetup>()`. Each shows to the users whom its `can_view` lets see it. None by
    /// default.
    fn header_widgets(widgets: Widgets<Self::User>) -> Widgets<Self::User> {
        widgets
    }

    /// The widgets below the page's content, built on `widgets`. None by default.
    fn footer_widgets(widgets: Widgets<Self::User>) -> Widgets<Self::User> {
        widgets
    }

    /// The table under the page's form, if any: a resource's records through its own table, or the
    /// rows of a [`TableSource`], such as a search engine's report. It is built for each request.
    fn table() -> Option<PageTable<Self::User>> {
        None
    }

    /// The page's absolute URL, which follows the panel's path, for a link such as a sidebar item's
    /// [`url_using`](crate::NavigationItem::url_using) or a notification's.
    ///
    /// # Errors
    ///
    /// Fails when no panel registers the page.
    fn url() -> laravel::Result<String>
    where
        Self: Sized,
    {
        laravel::url::route(pages::show::<Self>, ())
    }
}

/// A page of the panel, a schema [`Page`] or a [`CustomPage`](crate::custom::CustomPage): what the
/// actions in its header ([`PageAction`](crate::action::PageAction)) know of it, so that an action is
/// the same type whichever kind of page shows it. `#[halogen::page]` implements it for a schema page,
/// and every custom page has it from its `CustomPage`.
#[diagnostic::on_unimplemented(
    message = "`{Self}` isn't a page of the panel",
    label = "no `impl halogen::Page` or `impl halogen::custom::CustomPage` for this type",
    note = "add `#[halogen::page(..)]` to an `impl {Self}` block, or implement `halogen::custom::CustomPage`"
)]
pub trait PanelPage: Send + Sync + 'static {
    /// The panel's user model.
    type User: PanelUser;

    /// The page's path segment under the panel, such as `settings`.
    const SLUG: &'static str;

    /// Runs `write`, the page's submit or one of its actions, in a database transaction on the
    /// default connection when `enabled`, which the panel's
    /// [`database_transactions`](crate::Panel::database_transactions) sets, so that an error rolls
    /// back every query that it ran. `#[halogen::page]` implements it. Halogen has no database driver
    /// of its own, so a custom page that writes implements it as
    /// `laravel::db::transaction(async move |_| write.await)` when `enabled`. It runs `write` alone by
    /// default.
    fn transaction<'a, T: Send + 'a>(enabled: bool, write: BoxFuture<'a, T>) -> BoxFuture<'a, T> {
        let _ = enabled;
        write
    }
}

/// The table under a schema page's form, which [`Page::table`] gives: a resource's records or a
/// [`TableSource`]'s rows. Its state lives under `table` in the page's query string, as
/// `table[page]=2`, and its visits reload it alone.
pub struct PageTable<U> {
    content: TableContent<U>,
}

enum TableContent<U> {
    Resource(TableDefaults),
    Source(Box<dyn SourceTable<U>>),
}

impl<U: PanelUser> PageTable<U> {
    /// The records of the resource `R` in `R`'s own table, as the [`TableWidget`] narrows them, for
    /// the users whom `R`'s policy lets list them, as in
    /// `PageTable::resource(TableWidget::<CommentResource>::new().limit(10))`.
    pub fn resource<R: ModelResource>(table: TableWidget<R>) -> Self {
        Self {
            content: TableContent::Resource(table.into_defaults()),
        }
    }

    /// The rows that `source` reads for the user, in `table`. The panel refuses to boot when the
    /// table sorts, searches or filters in a way that the source doesn't offer (see
    /// [`source_problems`]). Its rows have no record pages or actions.
    pub fn source<S: TableSource<U>>(source: S, table: Table<S::Row>) -> Self {
        Self {
            content: TableContent::Source(Box::new(Sourced {
                source,
                table,
                user: PhantomData,
            })),
        }
    }

    /// What `owner`'s table claims that its source can't do.
    fn problems(&self, owner: &str) -> Vec<String> {
        match &self.content {
            TableContent::Resource(_) => Vec::new(),
            TableContent::Source(source) => source.problems(owner),
        }
    }

    /// The table's data for `user` on the page at `slug`, from its own query in `query_string`.
    pub(crate) async fn data(
        self,
        panel: &Panel<U>,
        user: &U,
        slug: &str,
        query_string: &str,
    ) -> laravel::Result<Value> {
        let query = scoped_query(query_string, TABLE);
        match self.content {
            TableContent::Resource(defaults) => {
                Ok(serde_json::to_value(table_page(panel, user, defaults, &query).await?)?)
            }
            TableContent::Source(source) => source.data(user, slug, &query).await,
        }
    }
}

/// The namespace of a page's table in the query string, and its prop.
pub(crate) const TABLE: &str = "table";

/// A [`TableSource`] with its table, its type erased.
trait SourceTable<U>: Send + Sync {
    fn problems(&self, owner: &str) -> Vec<String>;

    fn data<'a>(&'a self, user: &'a U, slug: &'a str, query_string: &'a str) -> BoxFuture<'a, Value>;
}

struct Sourced<U, S: TableSource<U>> {
    source: S,
    table: Table<S::Row>,
    user: PhantomData<fn(&U)>,
}

impl<U: PanelUser, S: TableSource<U>> SourceTable<U> for Sourced<U, S> {
    fn problems(&self, owner: &str) -> Vec<String> {
        source_problems::<U, S>(owner, &self.table)
    }

    /// The page of rows that the query asks for, as a table widget's data: a numbered page when the
    /// source counts its rows, or else one that offers the next page while this one is full.
    fn data<'a>(&'a self, user: &'a U, slug: &'a str, query_string: &'a str) -> BoxFuture<'a, Value> {
        Box::pin(async move {
            let table = self.table.to_schema();
            let query = TableQuery::parse(query_string).with_defaults(&table, query_string);
            let asked = SourceQuery::new(&self.table, &query);
            let page = self.source.records(&asked, user).await?;
            let full = page.rows.len() as u64 >= asked.per_page;
            let rows = page
                .rows
                .iter()
                .map(serde_json::to_value)
                .collect::<Result<Vec<_>, _>>()?;
            let records = match page.total {
                Some(total) => serde_json::to_value(Paginator::new(rows, total, asked.per_page, asked.page))?,
                // laravel-rust's `SimplePaginator` has no public constructor, so its JSON is written here.
                None => {
                    let from = (!rows.is_empty()).then(|| asked.offset() + 1);
                    let to = from.map(|from| from + rows.len() as u64 - 1);
                    json!({
                        "current_page": asked.page,
                        "data": rows,
                        "from": from,
                        "to": to,
                        "per_page": asked.per_page,
                        "next_page_url": full.then(|| format!("?{TABLE}[page]={}", asked.page + 1)),
                        "prev_page_url": (asked.page > 1).then(|| format!("?{TABLE}[page]={}", asked.page - 1)),
                    })
                }
            };
            let name = std::any::type_name::<S::Row>().rsplit("::").next().unwrap_or_default();
            let labels = Labels::new(name);
            let resource = schema::Resource {
                v: Version,
                slug: slug.to_owned(),
                model_label: labels.model_label,
                plural_model_label: labels.plural_model_label,
                navigation_label: labels.navigation_label,
                record_route_key_name: <S::Row as Row>::KEY.to_owned(),
                table,
                ..schema::Resource::default()
            };
            Ok(json!({
                "resource": resource,
                "records": records,
                "can": {},
                "recordActions": {},
                "query": query,
                "paginated": self.table.is_paginated(),
            }))
        })
    }
}

/// A page that [`Panel::page`](crate::Panel::page) registered, with its form built once and its type
/// erased.
pub(crate) trait AnyPage<U>: Send + Sync + 'static {
    /// The `TypeId` of the page's type, which its handlers find it by.
    fn page_type(&self) -> TypeId;

    fn as_any(&self) -> &dyn Any;

    fn slug(&self) -> &'static str;

    /// Its sidebar item, when it has one, before its group and visibility.
    fn navigation(&self) -> Option<Navigation>;

    /// The badge of its sidebar item for `user`, when the page has one.
    fn navigation_badge<'a>(&'a self, user: &'a U) -> Option<BoxFuture<'a, Option<Badge>>>;

    /// Whether `user` may open the page.
    fn can_access<'a>(&'a self, user: &'a U) -> BoxFuture<'a, bool>;

    /// Whether `user` may open the page, with the denial's message.
    fn authorize<'a>(&'a self, user: &'a U) -> BoxFuture<'a, Access>;

    /// The actions in the page's header: the [`PageActions`] of the page's type.
    fn header_actions(&self) -> &dyn Any;

    /// The rules of the file field at `path` for which `user` uploads a file: one of the page's form,
    /// or with `action`, one of the modal of the action of that name in its header. The user must be
    /// allowed to open the page, to run the action and to change the field: a `403` otherwise, and a
    /// `404` for a path that names no file field.
    fn upload_rules<'a>(&'a self, user: &'a U, action: Option<&'a str>, path: &'a str) -> BoxFuture<'a, FileRules>;

    /// The related models of the page's relationship selects, by field, whose resources serve their
    /// options: a dashboard's filters'. A schema page has none.
    fn related_models(&self) -> Vec<(&'static str, TypeId)> {
        Vec::new()
    }

    /// Adds the page's routes to the panel's group of logged-in users.
    fn routes(&self, route: &mut Router);
}

/// What the sidebar shows of a page.
pub(crate) struct Navigation {
    pub label: &'static str,
    pub icon: Option<Icon>,
    pub group: Option<&'static (dyn HasLabel + Sync)>,
    pub sort: Option<i32>,
}

/// The page `P` with its form, its header actions and its widgets.
pub(crate) struct Registered<P: Page> {
    form: Form<P::Data>,
    actions: PageActions<P>,
    header_widgets: Vec<WidgetConfiguration<P::User>>,
    footer_widgets: Vec<WidgetConfiguration<P::User>>,
}

impl<P: Page> Registered<P> {
    /// Builds the page's form.
    pub(crate) fn new() -> Self {
        Self {
            form: P::components(Form::new()),
            actions: P::header_actions(PageActions::new()),
            header_widgets: P::header_widgets(Widgets::new()).into_vec(),
            footer_widgets: P::footer_widgets(Widgets::new()).into_vec(),
        }
    }

    /// What keeps the page from booting, each naming the page `name`: its fields' conditions read one
    /// another in a cycle, a field needs what only a resource has: a `unique` rule, which needs a
    /// table, or options that a resource's routes serve, as a relationship select or a select whose
    /// options follow another field; a widget in both its header and its footer, or placed on a
    /// resource's page; or a table that its source can't fill.
    pub(crate) fn problems(&self, name: &str) -> Vec<String> {
        let mut problems = Vec::new();
        for widget in &self.header_widgets {
            if self.footer_widgets.iter().any(|below| below.name() == widget.name()) {
                problems.push(format!(
                    "{name} shows the widget `{}` in both its header and its footer, whose data would share one prop",
                    widget.name(),
                ));
            }
        }
        for widget in self.header_widgets.iter().chain(&self.footer_widgets) {
            if !widget.pages().is_empty() {
                problems.push(format!(
                    "{name}'s widget `{}` is placed on a resource's page with `on`, but a page shows each of its \
                     widgets: leave `on` to a resource's header and footer widgets",
                    widget.name(),
                ));
            }
        }
        if let Some(table) = P::table() {
            problems.extend(table.problems(&format!("{name}'s table")));
        }
        if let Err(error) = self.form.check(&[]) {
            problems.push(format!("{name}'s form: {error}"));
        }
        problems.extend(live_fields_problem(&self.form, &format!("{name}'s form")));
        problems.extend(form_action::problems::<P::User>(
            &format!("{name}'s form"),
            &self.form.actions().collect::<Vec<_>>(),
        ));
        if !P::HAS_SUBMIT {
            problems.extend(form_action::form_actions_problem(
                &self.form,
                &format!("{name}'s read-only form"),
            ));
        }
        for field in self.form.fields() {
            let need = if field.is_unique() {
                "a `unique` rule needs a table"
            } else if field.relationship().is_some() {
                "a relationship select needs a resource of its records"
            } else if field.options_from().is_some() {
                "a select whose options follow another field needs a resource to serve them"
            } else {
                continue;
            };
            problems.push(format!(
                "{name} can't show `{}`: {need}, which a page hasn't",
                field.name()
            ));
        }
        problems
    }

    pub(crate) fn form(&self) -> &Form<P::Data> {
        &self.form
    }

    pub(crate) fn actions(&self) -> &PageActions<P> {
        &self.actions
    }

    /// The page's schema, with every field of its form.
    pub(crate) fn schema(&self) -> schema::Page {
        schema::Page {
            v: Version,
            slug: P::SLUG.into(),
            title: P::TITLE.into(),
            subheading: None,
            form: self.form.to_schema(),
            has_submit: P::HAS_SUBMIT,
            submit_denial: None,
            header_actions: self.actions.to_schema(),
            max_content_width: P::MAX_CONTENT_WIDTH,
        }
    }

    pub(crate) fn header_widgets(&self) -> &[WidgetConfiguration<P::User>] {
        &self.header_widgets
    }

    pub(crate) fn footer_widgets(&self) -> &[WidgetConfiguration<P::User>] {
        &self.footer_widgets
    }

    /// The operation of the page's form: a page that `submits` for the user edits the data that `mount`
    /// gave, or creates it from its fields' defaults, and one that doesn't shows it read-only.
    pub(crate) fn operation(mounted: bool, submits: bool) -> Operation {
        match (P::HAS_SUBMIT && submits, mounted) {
            (false, _) => Operation::View,
            (true, true) => Operation::Edit,
            (true, false) => Operation::Create,
        }
    }

    /// Validates `user`'s `input` against the form, as a resource's save does, stores the uploads that
    /// its file fields submit, and decodes it into the page's data, with the files that the submit
    /// commits once it succeeds. `mounted` is the data that the form started from, whose values the
    /// fields that the user may not change keep, and whose paths its file fields may keep. A
    /// Precognition request stops once its fields are valid.
    pub(crate) async fn validate(
        &self,
        user: &P::User,
        input: Map<String, Value>,
        mounted: Option<Map<String, Value>>,
    ) -> laravel::Result<(P::Data, StoredFiles)> {
        let operation = Self::operation(mounted.is_some(), true);
        let rules = laravel::validation::Rules::new();
        let unique = |_| -> laravel::validation::Rule { unreachable!("`Registered::new` rejects a unique field") };
        let validated = FormInput::validate(
            &self.form,
            operation,
            user,
            input,
            mounted.as_ref(),
            rules,
            &[],
            &[],
            unique,
        )
        .await?;
        Precognition::stop()?;
        let mut values = validated.into_values();
        let stored = mounted.clone().map(Value::Object);
        let files = store_files(
            &self.form,
            &UploadTarget::Page(P::SLUG.to_owned()),
            &mut values,
            stored.as_ref(),
        )
        .await?;
        for (name, value) in mounted.into_iter().flatten() {
            values.entry(name).or_insert(value);
        }
        match P::Data::decode(values) {
            Ok(data) => Ok((data, files)),
            Err(error) => {
                files.discard().await;
                Err(error)
            }
        }
    }
}

impl<P: Page> AnyPage<P::User> for Registered<P> {
    fn page_type(&self) -> TypeId {
        TypeId::of::<P>()
    }

    fn as_any(&self) -> &dyn Any {
        self
    }

    fn slug(&self) -> &'static str {
        P::SLUG
    }

    fn navigation(&self) -> Option<Navigation> {
        P::SHOULD_REGISTER_NAVIGATION.then_some(Navigation {
            label: P::NAVIGATION_LABEL,
            icon: P::NAVIGATION_ICON,
            group: P::NAVIGATION_GROUP,
            sort: P::NAVIGATION_SORT,
        })
    }

    fn navigation_badge<'a>(&'a self, user: &'a P::User) -> Option<BoxFuture<'a, Option<Badge>>> {
        P::navigation_badge(user).map(|badge| Box::pin(badge) as BoxFuture<'a, Option<Badge>>)
    }

    fn can_access<'a>(&'a self, user: &'a P::User) -> BoxFuture<'a, bool> {
        Box::pin(async move { Ok(P::authorize(user).await?.allowed()) })
    }

    fn authorize<'a>(&'a self, user: &'a P::User) -> BoxFuture<'a, Access> {
        Box::pin(P::authorize(user))
    }

    fn header_actions(&self) -> &dyn Any {
        &self.actions
    }

    fn upload_rules<'a>(
        &'a self,
        user: &'a P::User,
        action: Option<&'a str>,
        path: &'a str,
    ) -> BoxFuture<'a, FileRules> {
        Box::pin(async move {
            P::authorize(user).await?.authorize()?;
            if let Some(action) = action {
                return self.actions.upload_rules(user, action, path).await;
            }
            if !P::HAS_SUBMIT {
                return Err(laravel::abort(404));
            }
            P::authorize_submit(user).await?.authorize()?;
            let operation = Self::operation(P::mount(user).await?.is_some(), true);
            let fields: Vec<_> = self.form.fields().collect();
            upload_rules(&fields, &self.form.access(user).await?, path, operation)
        })
    }

    fn routes(&self, route: &mut Router) {
        let path = format!("/{}", P::SLUG);
        route.get(&path, pages::show::<P>);
        if P::HAS_SUBMIT {
            route
                .patch(&path, pages::update::<P>)
                .middleware(HandlePrecognitiveRequests);
        }
        route
            .post(&format!("{path}/actions/{{action}}"), page_action_runs::store::<P>)
            .middleware(HandlePrecognitiveRequests);
        if P::HAS_SUBMIT {
            route.post(
                &format!("{path}/form-actions/{{action}}"),
                form_action_runs::pages::store::<P>,
            );
        }
    }
}
