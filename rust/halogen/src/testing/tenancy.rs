//! The requests of a panel with tenants under one of its tenants, and the kit that holds a tenant's
//! requests to its own records: [`assert_tenant_isolation`] and [`assert_tenant_owns`].

use std::any::TypeId;
use std::sync::Arc;

use laravel::Application;
use laravel::auth::Authenticatable;
use laravel::http::StatusCode;
use laravel::http::client::Attachment;
use laravel::testing::{MakesHttpRequests, TestRequest, TestResponse};
use serde::Serialize;
use serde_json::{Value, json};

use super::{AssertsHalogenPages, ExportChoice, FormData, PassesMultiFactorChallenges, SubmitsHalogenForms, TestPanel};
use crate::action::{DeleteAction, DeleteBulkAction};
use crate::http::PanelUser;
use crate::macro_support::{HasKey, StoredRecords};
use crate::panel::{AnyPanel, Panels};
use crate::resource::key_segment;
use crate::table::TAB;
use crate::tenancy::{self, Tenant};
use crate::{ModelResource, Resource};

impl<U: Authenticatable + Serialize, T> TestPanel<'_, U, T> {
    /// Sends the requests under `tenant`, at `{panel}/{tenant}`, where a panel with
    /// [`tenant`](crate::Panel::tenant)s answers its pages and resources, or on the tenant's host with
    /// a [tenant domain](crate::Panel::tenant_domain), as in
    /// `app.halogen().tenant(&forge).index::<PostResource>()`, or after [`panel`](Self::panel) for
    /// another panel. The tenant's segment is its route key, or the value of the panel's
    /// [`tenant_slug_attribute`](crate::Panel::tenant_slug_attribute), after its
    /// [`tenant_route_prefix`](crate::Panel::tenant_route_prefix).
    ///
    /// # Panics
    ///
    /// When the panel has no tenants, and when the tenant's slug attribute isn't a string or a number,
    /// or its route key isn't one label of a host on its tenant domain.
    pub fn tenant<M: Tenant>(self, tenant: &M) -> Self {
        self.rebase(|app, path| tenant_base(app, path, tenant))
            .keep_tenant(tenant)
    }
}

/// Where the requests under `tenant` go in the panel at `path`, a path that may start with its
/// domain's origin, as the route of the tenant's home in `app` writes it: `{path}/{tenant}`,
/// `{path}/{tenant:slug}` or `{path}/{prefix}/{tenant}`, or the panel's path on the tenant's host.
fn tenant_base<M: Tenant>(app: &Application, path: &str, tenant: &M) -> String {
    let panel = match path.split_once("://") {
        Some((_, rest)) => rest.find('/').map_or("", |slash| &rest[slash..]),
        None => path,
    };
    let domain = app.routes().iter().find_map(|route| {
        let domain = route.domain.as_deref()?;
        (domain.contains("{tenant}") && route.uri.trim_end_matches('/') == panel.trim_end_matches('/'))
            .then(|| domain.to_owned())
    });
    if let Some(domain) = domain {
        let host = tenancy::domain::host(&domain, &tenant.to_route_param())
            .unwrap_or_else(|| panic!("the tenant's route key isn't one label of a host of `{domain}`"));
        return format!("http://{host}{panel}");
    }
    let (prefix, attribute) = app
        .routes()
        .iter()
        .find_map(|route| tenant_route(route.uri.strip_prefix(panel)?))
        .unwrap_or_else(|| panic!("the panel at `{path}` has no tenants: give it some with `.tenant::<T>()`"));
    let segment = match attribute {
        None => tenant.to_route_param(),
        Some(attribute) => match serde_json::to_value(tenant)
            .ok()
            .and_then(|value| value.get(attribute).cloned())
        {
            Some(Value::String(slug)) => slug,
            Some(Value::Number(slug)) => slug.to_string(),
            _ => panic!("the tenant's slug attribute `{attribute}` isn't a string or a number"),
        },
    };
    format!("{path}{}", tenancy::tenant_path(prefix, &segment))
}

/// The route prefix and the slug attribute of the route of a tenant's home whose path under the panel's
/// is `rest`, as `/publication/{tenant:slug}`, or none for another route.
fn tenant_route(rest: &str) -> Option<(Option<&str>, Option<&str>)> {
    let rest = rest.trim_end_matches('/');
    let (prefix, parameter) = match rest.strip_prefix('/')?.split_once('/') {
        Some((prefix, parameter)) => (Some(prefix), parameter),
        None => (None, rest.strip_prefix('/')?),
    };
    let inner = parameter.strip_prefix("{tenant")?.strip_suffix('}')?;
    if prefix.is_some_and(|prefix| prefix.contains(['{', '/'])) {
        return None;
    }
    match inner.strip_prefix(':') {
        Some(attribute) => Some((prefix, Some(attribute))),
        None if inner.is_empty() => Some((prefix, None)),
        None => None,
    }
}

/// Asserts that `user`, under their `own_tenant`, reaches nothing of `other_record`, a record of the
/// resource `R` that belongs to another tenant, through every request that the panel registering `R`
/// accepts, and that none of them writes to it:
///
/// - the list, and the list searched for the record's title, leave it out;
/// - its View and edit pages, its update, a Precognition request of its update, `DeleteAction` on it
///   and a create of each relation manager under it answer `404`;
/// - `DeleteBulkAction` on it deletes nothing;
/// - the options of every relationship field and filter of the panel's resources that relate to `R`'s
///   model leave it out, searched for its title or not;
/// - an upload to `R`'s first file field for its edit page is refused;
/// - an export of its key alone exports no row;
/// - the global search finds no link to it.
///
/// The record is then as it was stored before the requests, and `R`'s model has as many records.
/// Every request's session has passed `user`'s multi-factor challenge, as after the panel's login.
///
/// ```ignore
/// #[laravel::test]
/// async fn the_forge_reaches_nothing_of_the_anvil(app: Application) -> laravel::Result<()> {
///     let editor = staff(Role::Editor).await?;
///     let (forge, anvil) = (publication("forge").await?, publication("anvil").await?);
///     let post = Post::factory().for_(Post::publication, &anvil).create().await?;
///     assert_tenant_isolation::<PostResource, _>(&app, &editor, &forge, &post).await
/// }
/// ```
///
/// # Errors
///
/// Fails when the stored record can't be read.
///
/// # Panics
///
/// Panics, naming the request, when one reaches the record, lists or offers it, or writes to it, and
/// when no panel of `R`'s users registers `R`.
pub async fn assert_tenant_isolation<R, T>(
    app: &Application,
    user: &R::User,
    own_tenant: &T,
    other_record: &R::Model,
) -> laravel::Result<()>
where
    R: ModelResource + Resource<R::User> + Default,
    R::User: PanelUser,
    R::Model: Serialize + StoredRecords,
    T: Tenant,
{
    let kit = Kit::<R, T>::new(app, user, own_tenant).await?;
    let other = Other::of(&kit.resource, other_record).await?;
    let count = R::Model::stored_count().await?;

    kit.lists(&other).await;
    kit.pages(&other).await;
    kit.writes(&other).await?;
    kit.options(&other).await;
    kit.relation_managers(&other).await;
    kit.upload(&other).await;
    kit.export(&other).await;
    kit.global_search(&other).await;

    kit.unchanged(&other, "requests").await?;
    assert_eq!(
        R::Model::stored_count().await?,
        count,
        "a request under another tenant added or deleted `{}` records",
        kit.slug(),
    );
    Ok(())
}

/// Asserts that a create of the resource `R` by `user` under their `own_tenant` writes nothing of
/// another tenant:
///
/// - `forged`, a create whose ownership column names another tenant, as a forged request would, saves
///   one record, which the list under `own_tenant` counts without its filters, on one of its tabs at
///   least, so that a record which the list's default filters or tab leave out counts too: the panel
///   took the column from the tenant;
/// - each of `foreign`, a create with a relationship value of another tenant, such as a category of
///   another publication, is refused with a validation error, and saves nothing.
///
/// ```ignore
/// assert_tenant_owns::<PostResource, _>(
///     &app,
///     &editor,
///     &forge,
///     FormData::new().set(Post::title, "Ours").set(Post::publication_id, anvil.id),
///     [FormData::new().set(Post::title, "Theirs").set(Post::category_id, anvil_section.id)],
/// )
/// .await?;
/// ```
///
/// # Errors
///
/// Fails when the model's records can't be counted.
///
/// # Panics
///
/// Panics, naming the input, when `forged` saves no record or one outside `own_tenant`, and when one
/// of `foreign` saves a record or isn't refused with a validation error.
pub async fn assert_tenant_owns<R, T>(
    app: &Application,
    user: &R::User,
    own_tenant: &T,
    forged: FormData<R::Model>,
    foreign: impl IntoIterator<Item = FormData<R::Model>>,
) -> laravel::Result<()>
where
    R: ModelResource + Resource<R::User> + Default,
    R::User: PanelUser,
    R::Model: StoredRecords,
    T: Tenant,
{
    let kit = Kit::<R, T>::new(app, user, own_tenant).await?;
    let create_url = kit.panel().create_url::<R>();

    let (count, listed) = (R::Model::stored_count().await?, kit.listed().await);
    let response = kit
        .send(kit.panel().store::<R>(forged).submitted_from(&create_url))
        .await;
    assert!(
        !has_errors(&response) && response.status().is_redirection(),
        "a `{}` create whose ownership column names another tenant must save, since the panel takes the column \
         from the request's tenant, but it answered {}",
        kit.slug(),
        describe(&response),
    );
    assert_eq!(
        R::Model::stored_count().await?,
        count + 1,
        "a `{}` create whose ownership column names another tenant saved no record",
        kit.slug(),
    );
    let now = kit.listed().await;
    assert!(
        now.iter().zip(&listed).any(|(now, before)| now > before),
        "a `{}` create whose ownership column names another tenant saved a record outside the request's tenant",
        kit.slug(),
    );

    for input in foreign {
        let count = R::Model::stored_count().await?;
        let response = kit
            .send(kit.panel().store::<R>(input).submitted_from(&create_url))
            .await;
        assert!(
            has_errors(&response),
            "a `{}` create with a relationship value of another tenant must be refused with a validation error, \
             but it answered {}",
            kit.slug(),
            describe(&response),
        );
        assert_eq!(
            R::Model::stored_count().await?,
            count,
            "a `{}` create with a relationship value of another tenant saved a record",
            kit.slug(),
        );
    }
    Ok(())
}

/// The requests of the isolation kit, as `user` under their `own_tenant`, in the panel registering `R`.
struct Kit<'a, R: ModelResource, T> {
    app: &'a Application,
    user: &'a R::User,
    own_tenant: &'a T,
    any: Arc<AnyPanel<R::User>>,
    resource: R,
}

/// The record of another tenant, by its route key, its primary key and its title, as it was stored
/// before the requests.
struct Other {
    key: String,
    primary: Value,
    title: String,
    stored: Option<Value>,
    /// What an update that reached the record would write: its values, each text one changed.
    forged: Value,
}

impl Other {
    async fn of<R>(resource: &R, record: &R::Model) -> laravel::Result<Self>
    where
        R: ModelResource + Resource<R::User>,
        R::Model: Serialize + StoredRecords,
    {
        let json = serde_json::to_value(record)?;
        let name = resource.schema().declared().record_route_key_name;
        let key = text(json.get(&name)).ok_or_else(|| {
            laravel::Error::msg(format!(
                "a `{}` record serializes no route key `{name}`",
                resource.identity().slug()
            ))
        })?;
        let primary = json.get(<R::Model as HasKey>::KEY_COLUMN).cloned().ok_or_else(|| {
            laravel::Error::msg(format!(
                "a `{}` record serializes no primary key",
                resource.identity().slug()
            ))
        })?;
        let erased = crate::ErasedRecord::new(resource.identity().slug(), record);
        let title = resource
            .identity()
            .record_title(&erased)
            .unwrap_or_else(|_| key.clone());
        let mut forged = json;
        if let Some(values) = forged.as_object_mut() {
            for value in values.values_mut() {
                if let Value::String(text) = value {
                    text.push_str(" (forged)");
                }
            }
        }
        Ok(Self {
            stored: R::Model::stored(primary.clone()).await?,
            key,
            primary,
            title,
            forged,
        })
    }

    /// Whether `value`, an option's or a link's key, is the record's.
    fn is(&self, value: Option<&Value>) -> bool {
        text(value).is_some_and(|value| value == self.key || Some(&value) == text(Some(&self.primary)).as_ref())
    }
}

/// `value` as text, when it is a string or a number.
fn text(value: Option<&Value>) -> Option<String> {
    match value? {
        Value::String(text) => Some(text.clone()),
        Value::Number(number) => Some(number.to_string()),
        _ => None,
    }
}

impl<'a, R, T> Kit<'a, R, T>
where
    R: ModelResource + Resource<R::User> + Default,
    R::User: PanelUser,
    T: Tenant,
{
    async fn new(app: &'a Application, user: &'a R::User, own_tenant: &'a T) -> laravel::Result<Self> {
        let any = laravel::resolve::<Panels>()
            .await?
            .all::<R::User>()
            .into_iter()
            .find(|panel| panel.resource_slugs.contains_key(&TypeId::of::<R>()))
            .unwrap_or_else(|| {
                let name = crate::boot::short_name::<R>();
                panic!("no panel registers `{name}`: add it with `.resource::<{name}>()`")
            });
        Ok(Self {
            app,
            user,
            own_tenant,
            any,
            resource: R::default(),
        })
    }

    fn slug(&self) -> &str {
        self.resource.identity().slug()
    }

    /// The requests of the panel registering `R`, under the user's own tenant.
    fn panel(&self) -> TestPanel<'a, R::User> {
        TestPanel::at(self.app, self.any.id.name, &self.any.path, self.any.domain.as_deref()).tenant(self.own_tenant)
    }

    /// The absolute URL of `path` under the tenant, as `/posts/fields/category_id/options`.
    fn url(&self, path: &str) -> String {
        let index = self.panel().index_url::<R>();
        let base = index.strip_suffix(&format!("/{}", self.slug())).unwrap_or(&index);
        format!("{base}{path}")
    }

    /// Sends `request` as the user, past their multi-factor challenge.
    async fn send(&self, request: TestRequest) -> TestResponse {
        request
            .acting_as(self.user)
            .with_multi_factor_challenge_passed(self.user)
            .await
    }

    /// Sends `request`, and asserts that its status is one that `expected` accepts.
    async fn expect(&self, request: TestRequest, step: &str, expected: impl Fn(StatusCode) -> bool) -> TestResponse {
        let response = self.send(request).await;
        assert!(
            expected(response.status()),
            "under another tenant, the `{}` record's {step} answered {}",
            self.slug(),
            describe(&response),
        );
        response
    }

    /// How many records the list under the tenant counts on each of its tabs, or on the list when it
    /// has none, with its filters cleared, as an empty `filter[]` clears them, so that its default
    /// filters leave nothing out.
    async fn listed(&self) -> Vec<u64> {
        let response = self
            .expect(self.panel().index::<R>(), "list", |status| status == StatusCode::OK)
            .await;
        let tabs: Vec<String> = response
            .assert_halogen()
            .prop("resource.table.tabs")
            .and_then(Value::as_array)
            .map(|tabs| {
                tabs.iter()
                    .filter_map(|tab| tab.get("name").and_then(Value::as_str).map(str::to_owned))
                    .collect()
            })
            .unwrap_or_default();
        let queries: Vec<Vec<(&str, &str)>> = match tabs.is_empty() {
            true => vec![vec![("filter[]", "")]],
            false => tabs
                .iter()
                .map(|tab| vec![("filter[]", ""), (TAB, tab.as_str())])
                .collect(),
        };
        let mut counts = Vec::with_capacity(queries.len());
        for query in queries {
            let request = self.panel().query(query).index::<R>();
            let response = self.expect(request, "list", |status| status == StatusCode::OK).await;
            let page = response.assert_halogen().load_table().await;
            counts.push(
                page.prop("records.total")
                    .and_then(Value::as_u64)
                    .or_else(|| {
                        page.prop("records.data")
                            .and_then(Value::as_array)
                            .map(|rows| rows.len() as u64)
                    })
                    .unwrap_or_default(),
            );
        }
        counts
    }

    /// The list, and the list searched for the record's title, leave it out.
    async fn lists(&self, other: &Other) {
        for (request, step) in [
            (self.panel().index::<R>(), "list"),
            (
                self.panel().search(&other.title).index::<R>(),
                "list searched for its title",
            ),
        ] {
            let response = self.expect(request, step, |status| status == StatusCode::OK).await;
            response
                .assert_halogen()
                .load_table()
                .await
                .assert_can_not_see_table_records([&other.key]);
        }
    }

    /// Its View and edit pages are a `404`.
    async fn pages(&self, other: &Other) {
        let panel = self.panel();
        for (url, step) in [
            (panel.record_url::<R>(&other.key, ""), "View page"),
            (panel.record_url::<R>(&other.key, "/edit"), "edit page"),
        ] {
            self.expect(self.app.get(url), step, not_found).await;
        }
    }

    /// Its update, a Precognition request of it, `DeleteAction` and `DeleteBulkAction` on it write
    /// nothing, and answer no success: a `404`, or as the panel goes back from a write it refuses.
    async fn writes(&self, other: &Other) -> laravel::Result<()>
    where
        R::Model: StoredRecords,
    {
        let panel = self.panel();
        let update = || panel.update_raw::<R>(&other.key, &other.forged);
        let writes = [
            (update(), "update"),
            (update().header("precognition", "true"), "Precognition update"),
            (panel.call_action::<R, DeleteAction>(&other.key, ()), "`DeleteAction`"),
            (
                panel.call_bulk_action::<R, DeleteBulkAction>([&other.key], ()),
                "`DeleteBulkAction`",
            ),
        ];
        for (request, step) in writes {
            self.expect(request, step, |status| {
                !status.is_success() && !status.is_server_error()
            })
            .await;
            self.unchanged(other, step).await?;
        }
        Ok(())
    }

    /// Asserts that the record is as it was stored before the requests, after `step`.
    async fn unchanged(&self, other: &Other, step: &str) -> laravel::Result<()>
    where
        R::Model: StoredRecords,
    {
        let stored = R::Model::stored(other.primary.clone()).await?;
        assert!(
            stored == other.stored,
            "under another tenant, the {step} changed the `{}` record `{}`: it was {:?}, and is {stored:?}",
            self.slug(),
            other.key,
            other.stored,
        );
        Ok(())
    }

    /// The options of every relationship field and filter of the panel's resources that relate to
    /// `R`'s model leave it out.
    async fn options(&self, other: &Other) {
        let model = TypeId::of::<R::Model>();
        let search = form_urlencoded::Serializer::new(String::new())
            .append_pair("search", &other.title)
            .finish();
        for resource in self
            .any
            .resources
            .iter()
            .filter(|resource| resource.identity().parent_model().is_none())
        {
            for (name, _) in resource
                .identity()
                .relationships()
                .into_iter()
                .filter(|(_, related)| *related == model)
            {
                for kind in ["fields", "filters"] {
                    for query in ["", search.as_str()] {
                        let path = format!("/{}/{kind}/{name}/options?{query}", resource.identity().slug());
                        let step = format!("options of `{}`'s {kind} `{name}`", resource.identity().slug());
                        let response = self.send(self.app.get(self.url(&path))).await;
                        if response.status() != StatusCode::OK {
                            continue;
                        }
                        let offered = response
                            .json()
                            .as_array()
                            .is_some_and(|options| options.iter().any(|option| other.is(option.get("value"))));
                        assert!(
                            !offered,
                            "under another tenant, the {step} offer the `{}` record `{}`",
                            self.slug(),
                            other.key
                        );
                    }
                }
            }
        }
    }

    /// A create of each of `R`'s relation managers under it is a `404`.
    async fn relation_managers(&self, other: &Other) {
        let panel = self.panel();
        for manager in self.resource.schema().relation_managers() {
            let relation = manager.manager().relationship();
            let url = panel.record_url::<R>(&other.key, &format!("/relations/{relation}"));
            let step = format!("relation manager `{relation}`'s create");
            self.expect(self.app.post(url).json(json!({})), &step, not_found).await;
        }
    }

    /// An upload to `R`'s first file field for its edit page is refused.
    async fn upload(&self, other: &Other) {
        let Some(field) = self
            .resource
            .schema()
            .form_fields()
            .into_iter()
            .find(|field| field.upload().is_some())
        else {
            return;
        };
        let request = self
            .app
            .post(self.url("/uploads"))
            .header("accept", "application/json")
            .form([
                ("resource", self.slug().to_owned()),
                ("field", field.name().to_owned()),
                ("record", other.key.clone()),
            ])
            .attach("file", Attachment::fake_image("isolation.png", 16, 16));
        self.expect(request, "upload", |status| status.is_client_error()).await;
    }

    /// An export of its key alone exports no row.
    async fn export(&self, other: &Other) {
        let export = self.panel().export_with::<R>(ExportChoice::new().keys([&other.key]));
        let response = self.expect(export, "export", |status| !status.is_server_error()).await;
        if response.status() == StatusCode::OK {
            let rows = response.text().lines().filter(|line| !line.trim().is_empty()).count();
            assert!(
                rows <= 1,
                "under another tenant, an export of the `{}` record `{}` exported {} rows",
                self.slug(),
                other.key,
                rows.saturating_sub(1)
            );
        }
    }

    /// The global search finds no link to it.
    async fn global_search(&self, other: &Other) {
        let response = self.send(self.panel().global_search(&other.title)).await;
        if response.status() != StatusCode::OK {
            return;
        }
        let record = format!("/{}/{}", self.slug(), key_segment(&other.key));
        let mut urls = Vec::new();
        collect_urls(&response.json(), &mut urls);
        let found = urls
            .iter()
            .any(|url| url.ends_with(&record) || url.contains(&format!("{record}/")));
        assert!(
            !found,
            "under another tenant, the global search finds the `{}` record `{}`",
            self.slug(),
            other.key
        );
    }
}

/// Whether `status` is a `404`.
fn not_found(status: StatusCode) -> bool {
    status == StatusCode::NOT_FOUND
}

/// Whether `response` refused a form's write with validation errors: a `422`, or a redirect back with
/// the error bag in the session.
fn has_errors(response: &TestResponse) -> bool {
    let in_session = response
        .session("errors")
        .and_then(Value::as_object)
        .is_some_and(|forms| {
            forms
                .values()
                .any(|errors| errors.as_object().is_some_and(|errors| !errors.is_empty()))
        });
    response.status() == StatusCode::UNPROCESSABLE_ENTITY || (response.status().is_redirection() && in_session)
}

/// The `url` strings anywhere in `value`.
fn collect_urls(value: &Value, urls: &mut Vec<String>) {
    match value {
        Value::Object(object) => {
            for (key, value) in object {
                match value {
                    Value::String(url) if key == "url" => urls.push(url.clone()),
                    _ => collect_urls(value, urls),
                }
            }
        }
        Value::Array(values) => values.iter().for_each(|value| collect_urls(value, urls)),
        _ => {}
    }
}

/// `response`'s status, with where it redirects to.
fn describe(response: &TestResponse) -> String {
    match response.header("location") {
        Some(location) => format!("{} to {location}", response.status()),
        None => response.status().to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_home_route_names_the_prefix_and_the_attribute() {
        assert_eq!(tenant_route("/{tenant}"), Some((None, None)));
        assert_eq!(tenant_route("/{tenant:slug}/"), Some((None, Some("slug"))));
        assert_eq!(tenant_route("/publication/{tenant}"), Some((Some("publication"), None)));
        assert_eq!(tenant_route("/{tenant}/posts"), None);
        assert_eq!(tenant_route("/{resource}"), None);
        assert_eq!(tenant_route(""), None);
    }

    #[test]
    fn a_search_answers_links_anywhere_in_its_groups() {
        let mut urls = Vec::new();
        collect_urls(
            &json!([{ "label": "Posts", "results": [{ "title": "Hello", "url": "http://localhost/admin/forge/posts/12/edit" }] }]),
            &mut urls,
        );
        assert_eq!(urls, ["http://localhost/admin/forge/posts/12/edit"]);
    }

    #[test]
    fn a_record_is_named_by_its_route_key_or_its_primary_key() {
        let other = Other {
            key: "hello".into(),
            primary: json!(12),
            title: "Hello".into(),
            stored: None,
            forged: json!({}),
        };
        assert!(other.is(Some(&json!("hello"))));
        assert!(other.is(Some(&json!(12))));
        assert!(other.is(Some(&json!("12"))));
        assert!(!other.is(Some(&json!(1))));
        assert!(!other.is(None));
    }
}
