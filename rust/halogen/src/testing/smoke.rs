use std::any::type_name;
use std::fmt::Display;

use laravel::Application;
use laravel::http::StatusCode;
use laravel::testing::{TestRequest, TestResponse};
use serde::Serialize;
use serde_json::{Map, Value};

use super::{AssertableHalogenPage, AssertsHalogenPages, InteractsWithHalogen, PassesMultiFactorChallenges, TestPanel};
use crate::action::DeleteAction;
use crate::http::PanelUser;
use crate::panel::Panels;
use crate::resource::pages::visible_schema;
use crate::schema::{Filter, Operation};
use crate::{Admin, ModelResource, NestedResource, RecordAbility, Resource, tenancy};

/// The password that a create's password fields take, longer than any panel's minimum.
const PASSWORD: &str = "smoke-Test-password-2026";

/// The range that a date filter applies in the smoke test, which holds any record's dates.
const DATES: &str = "1970-01-01..2999-12-31";

/// Asserts that the resource `R` works end to end for `user`, whom its policy allows every ability,
/// and that it refuses each of the `denied` users what its policy denies them. `factory` creates a
/// record of the resource's model, as `async || Post::factory().create().await` does.
///
/// In a panel with [`tenant`](crate::Panel::tenant)s, every request goes under `user`'s default
/// tenant, where the panel's login leads them, and `factory` creates its records there, as
/// `async || Post::factory().recycle(&forge).create().await` does.
///
/// As `user`, the test creates a record with `factory`, and then:
///
/// - visits the list, sorted by each sortable column both ways, with each filter applied, as a
///   ternary filter's both values, a select filter's first option, a relationship filter's first
///   related record, a date filter's widest range and a query filter on, and on each tab;
/// - visits the create page and the record's edit page, or a simple resource's list with its create
///   and edit modals open;
/// - updates the record with what its edit page's form submits, which must save it and go to its
///   edit page, or to its View page or the list when the resource's `edit_page_redirect` or the
///   panel goes there, or back to a simple resource's list;
/// - deletes the record with `DeleteAction`, after which its edit page is a `404`, or for a resource
///   that [soft-deletes](crate::SoftDeletes) its records, the list leaves it out;
/// - creates a record from the deleted record's values, as the create page's form submits them, with
///   each password field filled in and no upload, which must save it and open its page, or the list
///   when the resource's `create_page_redirect` or the panel goes there, or go back to a simple
///   resource's list with its create modal open.
///
/// Each of the `denied` users must be denied one ability at least, by the resource's policy or the
/// panel's, and is refused each that it is denied on a record that `factory` creates: the list for
/// `view_any`, the create page and a create for `create`, the edit page and an update for `update`,
/// and `DeleteAction` for `delete`. A page it is refused answers `403`, or `404` when the policy
/// hides the record with `Access::deny_as_not_found` or the resource's query scope leaves it out. A
/// write it is refused answers `403`, or goes back with the panel's error toast, and saves nothing.
///
/// Every request's session has passed its user's multi-factor challenge, as after the panel's login.
///
/// ```ignore
/// #[laravel::test]
/// async fn posts_pass_the_smoke_test(app: Application) -> laravel::Result<()> {
///     let editor = User::factory().editor().create().await?;
///     let viewer = User::factory().viewer().create().await?;
///     assert_resource_smoke::<PostResource>(&app, &editor, [&viewer], async || Post::factory().create().await).await
/// }
/// ```
///
/// # Panics
///
/// Panics, naming the step, when `user` is denied an ability, a page or a write fails, or a denied
/// user is allowed what the policy denies them or is denied nothing, and in a panel with tenants when
/// `user` belongs to none. A nested resource's pages live under a parent record, which
/// [`assert_nested_resource_smoke`] names: this one panics on it.
pub async fn assert_resource_smoke<'a, R>(
    app: &Application,
    user: &R::User,
    denied: impl IntoIterator<Item = &'a R::User>,
    factory: impl AsyncFn() -> laravel::Result<R::Model>,
) -> laravel::Result<()>
where
    R: ModelResource + Resource<R::User> + Default,
    R::User: PanelUser + 'a,
    R::Model: Serialize,
{
    let resource = R::default();
    assert!(
        resource.identity().parent_model().is_none(),
        "`{}` is nested under a parent record, whose key its smoke test takes: \
         `assert_nested_resource_smoke::<{}>(&app, &user, parent.id, denied, factory)`",
        resource.identity().slug(),
        type_name::<R>().rsplit("::").next().unwrap_or_default(),
    );
    let smoke = Smoke::<R> {
        panel: home(app, user).await?,
        resource,
    };
    Box::pin(smoke.run(user, denied, factory)).await
}

/// Asserts that the nested resource `N` works end to end under the record of its parent resource
/// whose route key is `parent`, as [`assert_resource_smoke`] does for a resource of its own: every
/// page and write goes under that record, as `/admin/meetups/1/agenda-items`, and `factory` creates
/// the records of the parent record's, as
/// `async || AgendaItem::factory().for_(AgendaItem::meetup, &meetup).create().await` does.
///
/// ```ignore
/// #[laravel::test]
/// async fn editors_set_a_meetups_programme(app: Application) -> laravel::Result<()> {
///     let (editor, moderator) = (staff(Role::Editor).await?, staff(Role::Moderator).await?);
///     let meetup = Meetup::factory().create().await?;
///     let item = async || AgendaItem::factory().for_(AgendaItem::meetup, &meetup).create().await;
///     assert_nested_resource_smoke::<AgendaItemResource>(&app, &editor, meetup.id, [&moderator], item).await
/// }
/// ```
///
/// # Panics
///
/// Panics as [`assert_resource_smoke`] does, and when `factory` creates a record under another
/// parent record, whose pages are a `404` under this one.
pub async fn assert_nested_resource_smoke<'a, N>(
    app: &Application,
    user: &N::User,
    parent: impl Display,
    denied: impl IntoIterator<Item = &'a N::User>,
    factory: impl AsyncFn() -> laravel::Result<N::Model>,
) -> laravel::Result<()>
where
    N: NestedResource + Resource<N::User> + Default,
    N::Parent: Resource<N::User> + Default,
    N::User: PanelUser + 'a,
    N::Model: Serialize,
{
    let smoke = Smoke::<N> {
        panel: home(app, user).await?.under::<N::Parent>(parent),
        resource: N::default(),
    };
    Box::pin(smoke.run(user, denied, factory)).await
}

impl<'a, R> Smoke<'a, R>
where
    R: ModelResource + Resource<R::User> + Default,
    R::User: PanelUser,
    R::Model: Serialize,
{
    /// The smoke test, as [`assert_resource_smoke`] describes it.
    async fn run<'u>(
        &self,
        user: &R::User,
        denied: impl IntoIterator<Item = &'u R::User>,
        factory: impl AsyncFn() -> laravel::Result<R::Model>,
    ) -> laravel::Result<()>
    where
        R::User: 'u,
    {
        let smoke = self;
        let record = factory().await?;
        let abilities = smoke.denied_abilities(user, &record).await?;
        assert!(
            abilities.is_empty(),
            "the `{}` smoke test runs as a user whom the policy allows everything, but it denies them {}",
            smoke.slug(),
            abilities.join(", ")
        );
        let key = smoke.route_key(&record)?;
        smoke.lists(user).await?;
        smoke
            .visit(
                smoke.panel().create::<R>(),
                user,
                smoke.page("Create"),
                "the create page",
            )
            .await;
        let edit = smoke
            .visit(smoke.panel().edit::<R>(&key), user, smoke.page("Edit"), "the edit page")
            .await;
        let input = edit.submitted_values();

        let (index_url, create_url, edit_url, show_url) = (
            smoke.panel().index_url::<R>(),
            smoke.panel().create_url::<R>(),
            smoke.panel().edit_url::<R>(&key),
            smoke.panel().show_url::<R>(&key),
        );
        let updated = smoke
            .panel()
            .update_raw::<R>(&key, &input)
            .acting_as_past_challenge(user)
            .from(&index_url)
            .await;
        smoke.saved(&updated, "an update with the edit page's input", |to| {
            [edit_url.as_str(), show_url.as_str(), index_url.as_str()].contains(&to)
        });

        let deleted = smoke
            .panel()
            .call_action::<R, DeleteAction>(&key, ())
            .acting_as_past_challenge(user)
            .from(&edit_url)
            .await;
        smoke.saved(&deleted, "a delete", |to| to == index_url);
        if R::SOFT_DELETES {
            // The record is in the trash, where its pages still reach it for a restore.
            let list = smoke.panel().index::<R>().acting_as_past_challenge(user).await;
            smoke.expect(&list, "the list after a delete into the trash", |status| {
                status == StatusCode::OK
            });
            list.assert_halogen()
                .load_table()
                .await
                .assert_can_not_see_table_records([&key]);
        } else {
            let gone = smoke.panel().edit::<R>(&key).acting_as_past_challenge(user).await;
            smoke.expect(&gone, "the deleted record's edit page", |status| {
                status == StatusCode::NOT_FOUND
            });
        }

        let created = smoke
            .panel()
            .store_raw::<R>(create_input(&edit))
            .acting_as_past_challenge(user)
            .from(&create_url)
            .await;
        smoke.saved(&created, "a create of the deleted record's values", |to| {
            match smoke.resource.identity().is_simple() {
                true => to == create_url,
                false => (to == index_url || to.starts_with(&format!("{index_url}/"))) && to != create_url,
            }
        });

        for denied in denied {
            smoke.refuses(user, denied, &factory().await?).await?;
        }
        Ok(())
    }
}

/// The requests to the panel [`Admin`](crate::Admin) of `user`, under their default tenant in a panel
/// with tenants.
async fn home<'a, U: PanelUser>(app: &'a Application, user: &U) -> laravel::Result<TestPanel<'a, U>> {
    let panel = app.halogen::<U>();
    let admin = laravel::resolve::<Panels>()
        .await?
        .find::<U>(Some(type_name::<Admin>()))
        .ok_or_else(|| laravel::Error::msg("the smoke test runs in the panel `Admin`, which isn't registered"))?;
    let Some(members) = admin.tenancy.members() else {
        return Ok(panel);
    };
    let segment = members
        .default_segment(user, admin.tenancy.attribute())
        .await?
        .unwrap_or_else(|| panic!("the smoke test runs under its user's default tenant, but they belong to none"));
    Ok(panel.rebase(|_, path| match admin.tenancy.domain.as_deref() {
        Some(domain) => {
            let host = tenancy::domain::host(domain, &segment)
                .unwrap_or_else(|| panic!("the tenant `{segment}` isn't one label of a host of `{domain}`"));
            format!("http://{host}{path}")
        }
        None => format!(
            "{path}{}",
            tenancy::tenant_path(admin.tenancy.route_prefix.as_deref(), &segment)
        ),
    }))
}

/// The smoke test of the resource `R`.
struct Smoke<'a, R: ModelResource> {
    panel: TestPanel<'a, R::User>,
    resource: R,
}

impl<'a, R> Smoke<'a, R>
where
    R: ModelResource + Resource<R::User> + Default,
    R::User: PanelUser,
    R::Model: Serialize,
{
    fn slug(&self) -> &str {
        self.resource.identity().slug()
    }

    fn panel(&self) -> TestPanel<'a, R::User> {
        self.panel.clone()
    }

    /// The component of the resource's page `name`, `Create` or `Edit`, or of its list, whose modal
    /// creates and edits a simple resource's records.
    fn page(&self, name: &str) -> &'static str {
        match (self.resource.identity().is_simple(), name) {
            (true, _) => "Halogen/Resources/Index",
            (false, "Create") => "Halogen/Resources/Create",
            (false, _) => "Halogen/Resources/Edit",
        }
    }

    /// The abilities that the policy denies `user`, on `record` for those of a record.
    async fn denied_abilities(&self, user: &R::User, record: &R::Model) -> laravel::Result<Vec<&'static str>> {
        let mut denied = Vec::new();
        if !self.resource.authorization().can_view_any(Some(user)).await? {
            denied.push("view_any");
        }
        if !self.resource.authorization().can_create(user).await? {
            denied.push("create");
        }
        for (ability, name) in [(RecordAbility::Update, "update"), (RecordAbility::Delete, "delete")] {
            if !R::check(user, record, ability).await?.allowed() {
                denied.push(name);
            }
        }
        Ok(denied)
    }

    /// The route key of `record`, as its URLs spell it.
    fn route_key(&self, record: &R::Model) -> laravel::Result<String> {
        let name = self.resource.schema().declared().record_route_key_name;
        let key = match serde_json::to_value(record)?.get(&name) {
            Some(Value::String(key)) => key.clone(),
            Some(Value::Number(key)) => key.to_string(),
            _ => panic!("a `{}` record serializes no route key `{name}`", self.slug()),
        };
        Ok(key)
    }

    /// Visits the list, sorted by each sortable column, with each filter applied and on each tab.
    async fn lists(&self, user: &R::User) -> laravel::Result<()> {
        let index = "Halogen/Resources/Index";
        self.visit(self.panel().index::<R>(), user, index, "the list").await;
        let (schema, _) = visible_schema(&self.resource, user).await?;
        for column in schema.table.columns.iter().filter(|column| column.sortable) {
            for sort in [column.name.clone(), format!("-{}", column.name)] {
                let step = format!("the list sorted by `{sort}`");
                self.visit(self.panel().query([("sort", &sort)]).index::<R>(), user, index, &step)
                    .await;
            }
        }
        for filter in &schema.table.filters {
            for (key, value) in self.filter_values(filter, user).await {
                let step = format!("the list filtered by `{key}={value}`");
                self.visit(self.panel().query([(&key, &value)]).index::<R>(), user, index, &step)
                    .await;
            }
        }
        for tab in &schema.table.tabs {
            let step = format!("the list's tab `{}`", tab.name);
            self.visit(
                self.panel().query([("tab", &tab.name)]).index::<R>(),
                user,
                index,
                &step,
            )
            .await;
        }
        Ok(())
    }

    /// The query string pairs that apply `filter`, by its kind.
    async fn filter_values(&self, filter: &Filter, user: &R::User) -> Vec<(String, String)> {
        let name = &filter.name;
        let one = |value: &str| vec![(format!("filter[{name}]"), value.to_owned())];
        match filter.component.as_str() {
            "TernaryFilter" => [one("1"), one("0")].concat(),
            "DateFilter" => one(DATES),
            "SelectFilter" => {
                let first = match filter.props.get("options") {
                    Some(Value::Object(options)) => options.keys().next().cloned(),
                    _ => {
                        let options = self
                            .panel()
                            .filter_options::<R>(name)
                            .acting_as_past_challenge(user)
                            .await;
                        self.expect(&options, &format!("the options of the `{name}` filter"), |status| {
                            status == StatusCode::OK
                        });
                        options.json()[0]["value"].as_str().map(str::to_owned)
                    }
                };
                let Some(first) = first else {
                    return Vec::new();
                };
                match filter.props.get("multiple") == Some(&Value::Bool(true)) {
                    true => vec![(format!("filter[{name}][]"), first)],
                    false => one(&first),
                }
            }
            _ => one("1"),
        }
    }

    /// Refuses `denied` each ability that the policy denies them on `record`, which `user`'s edit
    /// page gives the input of its writes.
    async fn refuses(&self, user: &R::User, denied: &R::User, record: &R::Model) -> laravel::Result<()> {
        let abilities = self.denied_abilities(denied, record).await?;
        let key = self.route_key(record)?;
        let refused = |status: StatusCode| status == StatusCode::FORBIDDEN || status == StatusCode::NOT_FOUND;
        let panel_access = self.panel().index::<R>().acting_as_past_challenge(denied).await;
        assert!(
            !abilities.is_empty() || panel_access.status() == StatusCode::FORBIDDEN,
            "the `{}` smoke test's denied user may do everything that the resource does",
            self.slug()
        );
        let all = panel_access.status() == StatusCode::FORBIDDEN;
        let is_denied = |ability: &str| all || abilities.contains(&ability);
        let edit = self
            .visit(self.panel().edit::<R>(&key), user, self.page("Edit"), "the edit page")
            .await;
        let input = edit.submitted_values();
        let (index_url, create_url) = (self.panel().index_url::<R>(), self.panel().create_url::<R>());

        if is_denied("view_any") {
            self.expect(&panel_access, "the list, to a denied user", |status| {
                status == StatusCode::FORBIDDEN
            });
        }
        if is_denied("create") {
            let page = self.panel().create::<R>().acting_as_past_challenge(denied).await;
            self.expect(&page, "the create page, to a denied user", refused);
            let created = self
                .panel()
                .store_raw::<R>(create_input(&edit))
                .acting_as_past_challenge(denied)
                .from(&create_url);
            self.refused_write(created, "a create by a denied user", &create_url)
                .await;
        }
        if is_denied("update") {
            let page = self.panel().edit::<R>(&key).acting_as_past_challenge(denied).await;
            self.expect(&page, "the edit page, to a denied user", refused);
            let updated = self
                .panel()
                .update_raw::<R>(&key, &input)
                .acting_as_past_challenge(denied)
                .from(&index_url);
            self.refused_write(updated, "an update by a denied user", &index_url)
                .await;
        }
        if is_denied("delete") {
            let deleted = self
                .panel()
                .call_action::<R, DeleteAction>(&key, ())
                .acting_as_past_challenge(denied)
                .from(&index_url)
                .await;
            self.expect(&deleted, "a delete by a denied user", refused);
            let kept = self.panel().edit::<R>(&key).acting_as_past_challenge(user).await;
            self.expect(
                &kept,
                "the edit page of a record that a denied user deleted",
                |status| status == StatusCode::OK,
            );
        }
        Ok(())
    }

    /// Sends `request`, a write that the user is denied, which answers `403` or `404`, or goes back to
    /// `back`, the page it was sent from, with the panel's error toast.
    async fn refused_write(&self, request: TestRequest, step: &str, back: &str) {
        let response = request.await;
        let status = response.status();
        if status == StatusCode::FORBIDDEN || status == StatusCode::NOT_FOUND {
            return;
        }
        self.saved(&response, step, |to| to == back);
    }

    /// Sends `request` as `user`, and asserts that it answers the Halogen page `component` of the
    /// resource.
    async fn visit(&self, request: TestRequest, user: &R::User, component: &str, step: &str) -> AssertableHalogenPage {
        let response = request.acting_as_past_challenge(user).await;
        self.expect(&response, step, |status| status == StatusCode::OK);
        let page = response.assert_halogen();
        page.component(component).resource::<R>();
        page
    }

    /// Asserts that `response` redirects to a URL that `to` accepts, by its path and query string.
    fn saved(&self, response: &TestResponse, step: &str, to: impl Fn(&str) -> bool) {
        let location = response.header("location").map(path_and_query);
        if response.status().is_redirection()
            && let Some(location) = location
            && to(location)
        {
            return;
        }
        self.fail(response, step);
    }

    /// Asserts that `response`'s status is one that `expected` accepts.
    fn expect(&self, response: &TestResponse, step: &str, expected: impl Fn(StatusCode) -> bool) {
        if !expected(response.status()) {
            self.fail(response, step);
        }
    }

    fn fail(&self, response: &TestResponse, step: &str) -> ! {
        let location = response
            .header("location")
            .map(|location| format!(" to {location}"))
            .unwrap_or_default();
        panic!(
            "the `{}` smoke test failed at {step}, which answered {}{location}\n\n{}",
            self.slug(),
            response.status(),
            response.text().chars().take(2000).collect::<String>()
        )
    }
}

/// The record of `page`, an edit page, as the create page's form submits it: with each password
/// field filled in, and no upload, as a create has none of the record's files.
fn create_input(page: &AssertableHalogenPage) -> Map<String, Value> {
    let mut input = page.submitted_form(Operation::Create);
    if let Some(components) = page.prop("resource.form.components") {
        fill_passwords_and_leave_out_files(components, &mut input);
    }
    input
}

/// Fills in each password of the fields of `components` in `input`, and removes each upload, in the
/// items of a list too.
fn fill_passwords_and_leave_out_files(components: &Value, input: &mut Map<String, Value>) {
    for component in components.as_array().into_iter().flatten() {
        let name = component["name"].as_str().unwrap_or_default();
        match component["component"].as_str() {
            Some("TextInput") if component["type"] == "password" => {
                input.insert(name.to_owned(), Value::String(PASSWORD.to_owned()));
            }
            Some("FileUpload") => {
                input.remove(name);
            }
            Some("Repeater") => {
                for item in items_of(input, name) {
                    if let Some(values) = item.as_object_mut() {
                        fill_passwords_and_leave_out_files(&component["children"], values);
                    }
                }
            }
            Some("Builder") => {
                for item in items_of(input, name) {
                    let mut blocks = component["blocks"].as_array().into_iter().flatten();
                    let block = blocks.find(|block| block["name"] == item["type"]);
                    let values = item.get_mut("data").and_then(Value::as_object_mut);
                    if let (Some(block), Some(values)) = (block, values) {
                        fill_passwords_and_leave_out_files(&block["children"], values);
                    }
                }
            }
            _ => fill_passwords_and_leave_out_files(&component["children"], input),
        }
    }
}

/// The items of the list `name` in `input`.
fn items_of<'a>(input: &'a mut Map<String, Value>, name: &str) -> impl Iterator<Item = &'a mut Value> {
    input.get_mut(name).and_then(Value::as_array_mut).into_iter().flatten()
}

/// The path and query string of `url`, without its scheme and host.
fn path_and_query(url: &str) -> &str {
    match url.split_once("://") {
        Some((_, rest)) => rest.find('/').map_or("/", |at| &rest[at..]),
        None => url,
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn a_create_fills_in_the_passwords_and_leaves_out_the_files_of_a_lists_items_too() {
        let photo = json!({ "component": "FileUpload", "name": "photo" });
        let pin = json!({ "component": "TextInput", "name": "pin", "type": "password" });
        let components = json!([
            { "component": "Section", "children": [photo, pin] },
            { "component": "Repeater", "name": "speakers", "children": [photo, { "component": "TextInput", "name": "name" }] },
            { "component": "Builder", "name": "sections", "blocks": [{ "name": "sponsor", "children": [photo, pin] }] },
        ]);
        let mut input = match json!({
            "photo": "a.png",
            "speakers": [{ "name": "Ann", "photo": "ann.png" }],
            "sections": [{ "type": "sponsor", "data": { "photo": "b.png" } }, { "type": "gone", "data": { "photo": "c.png" } }],
        }) {
            Value::Object(input) => input,
            _ => unreachable!(),
        };
        fill_passwords_and_leave_out_files(&components, &mut input);
        assert_eq!(
            Value::Object(input),
            json!({
                "pin": PASSWORD,
                "speakers": [{ "name": "Ann" }],
                "sections": [{ "type": "sponsor", "data": { "pin": PASSWORD } }, { "type": "gone", "data": { "photo": "c.png" } }],
            })
        );
    }

    #[test]
    fn a_location_is_compared_by_its_path() {
        assert_eq!(
            path_and_query("http://localhost/admin/posts/1/edit"),
            "/admin/posts/1/edit"
        );
        assert_eq!(path_and_query("/admin/posts?page=2"), "/admin/posts?page=2");
        assert_eq!(path_and_query("https://example.com"), "/");
    }
}
