mod actions;
mod entries;
mod form;
mod render_hooks;
mod table;
#[cfg(test)]
mod tests;
mod toasts;
mod widget;

use std::any::type_name;
use std::fmt::{self, Display};
use std::marker::PhantomData;
use std::ops::Deref;

use laravel::http::StatusCode;
use laravel::inertia::AssertablePage;
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::{Map, Value};

use self::actions::{action_names, flatten_actions};
use self::entries::{entry_names, find_entry};
use self::form::{FormState, key_string, shown_components};
use super::contract::{Wire, assert_contract, names_prop};
use crate::action::ActionName;
use crate::page::parse_record_page_path;
use crate::schema::props::{
    ActivityIndexProps, AuthConfirmPasswordProps, AuthEmailVerificationPromptProps, AuthLoginProps,
    AuthMultiFactorChallengeProps, AuthRegisterProps, AuthRequestPasswordResetProps, AuthResetPasswordProps,
    AuthSetUpRequiredMultiFactorAuthenticationProps, DashboardProps, ErrorProps, PagesShowProps, ResourcesCreateProps,
    ResourcesEditProps, ResourcesIndexProps, ResourcesRelatedProps, ResourcesViewProps, ScreensIndexProps,
    ScreensShowProps,
};
use crate::schema::{self, Operation, PageComponent};
use crate::{ModelResource, Page, RecordAbility, Resource};

const REDACTED_PROPS: [&str; 2] = ["panel", "head"];

const FRAMEWORK_PROPS: [&str; 2] = ["errors", "head"];

/// A page that Halogen rendered, such as a resource's list or edit page. Each assertion panics when
/// it fails, with the response's status, the error's or the toast's message, the page's component
/// and URL first, then what it expected, then the page's own props.
///
/// Reading a page of Halogen's, a [`PageComponent`], asserts that its props are those that its
/// props type in `halogen::schema::props` names, such as `ResourcesIndexProps`, with no other: a
/// key renamed on the server or in the props type fails the test that reads the page, as it fails
/// the renderer's type check. A prop that the application shares with `laravel::inertia::share` passes, unless it
/// takes the name of one of Halogen's. A partial reload's page, which
/// [`assert_halogen_partial_reload`](super::AssertsHalogenPages::assert_halogen_partial_reload)
/// reads, holds the props it asked for.
///
/// [`resource::<PostResource>()`](Self::resource) asserts the page's resource and types the page by
/// it, `R`, so that the assertions that name its model's columns take them typed:
/// `assert_table_column_exists(Post::title)`. [`schema_page::<SettingsPage>()`](Self::schema_page)
/// does the same for a schema page, by [`PageOf`], whose form's assertions take the columns of the
/// page's data: `assert_has_form_errors([Settings::site_name])`. The page dereferences to the framework's
/// `AssertablePage` for the other Inertia assertions, and repeats the common ones so that they
/// chain with Halogen's: `.equals(…)`, `.has(…)`.
pub struct AssertableHalogenPage<R = ()> {
    page: AssertablePage,
    status: StatusCode,
    is_partial: bool,
    resource: PhantomData<fn() -> R>,
}

/// The type of a schema page `P`'s [`AssertableHalogenPage`], which
/// [`schema_page`](AssertableHalogenPage::schema_page) gives, so that its form's assertions take the
/// columns of `P::Data`. A page isn't a resource, so it types the page through a type of its own.
pub struct PageOf<P>(PhantomData<fn() -> P>);

impl<P> fmt::Debug for PageOf<P> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.debug_struct("PageOf").finish_non_exhaustive()
    }
}

impl AssertableHalogenPage {
    #[track_caller]
    pub(super) fn new(page: AssertablePage, status: StatusCode, is_partial: bool) -> Self {
        let page = Self {
            is_partial,
            ..Self::unchecked(page, status)
        };
        page.assert_contract(None);
        page.assert_props();
        page
    }

    fn unchecked(page: AssertablePage, status: StatusCode) -> Self {
        Self {
            page,
            status,
            is_partial: false,
            resource: PhantomData,
        }
    }
}

impl<R> AssertableHalogenPage<R> {
    /// Assert the page component, such as `Halogen/Resources/Index`. Unlike `AssertablePage`'s, it
    /// doesn't look for a page file in the host's `resources/js/pages`.
    #[track_caller]
    pub fn component(&self, expected: &str) -> &Self {
        let actual = &self.page.page().component;
        self.check(actual == expected, || {
            format!("expected the Halogen page `{expected}`, but it's `{actual}`")
        })
    }

    /// Assert that the page belongs to the resource `S`, and type it by `S`, whose model's columns
    /// the assertions on its table and form then take: `.resource::<PostResource>()`. A nested
    /// resource's page is under a parent record, as `meetups/1/agenda-items`.
    #[track_caller]
    pub fn resource<S>(&self) -> AssertableHalogenPage<S>
    where
        S: Resource<S::User> + ModelResource + Default,
    {
        self.resource_at::<S>(S::default().identity().slug())
    }

    /// Assert the resource at the path its registration gives it, including the cluster when configured.
    #[track_caller]
    pub fn resource_at<S>(&self, slug: &str) -> AssertableHalogenPage<S>
    where
        S: Resource<S::User> + ModelResource + Default,
    {
        let is_nested = S::default().identity().parent_model().is_some();
        let actual = self.expect("resource.slug").as_str();
        self.check(actual.is_some_and(|actual| is_slug_of(actual, slug, is_nested)), || {
            format!(
                "expected the page of the `{slug}` resource, but it's of `{}`",
                actual.unwrap_or_default()
            )
        });
        AssertableHalogenPage {
            page: self.page.clone(),
            status: self.status,
            is_partial: self.is_partial,
            resource: PhantomData,
        }
    }

    /// Assert that the page is the schema page `P`, at its own slug, under its cluster's path when it
    /// joins one, and type it by `P`, whose data's columns the assertions on its form then take:
    /// `.schema_page::<SettingsPage>()`. A page that a panel registers at a slug of its own takes
    /// [`schema_page_at`](Self::schema_page_at).
    #[track_caller]
    pub fn schema_page<P: Page>(&self) -> AssertableHalogenPage<PageOf<P>> {
        let path = match P::CLUSTER {
            Some(cluster) => cluster.path(P::SLUG),
            None => P::SLUG.to_owned(),
        };
        self.schema_page_at::<P>(&path)
    }

    /// Assert that the page is the schema page `P` at `path` under the panel, the slug that
    /// [`Panel::page_with`](crate::Panel::page_with) gave it there, and type it as
    /// [`schema_page`](Self::schema_page) does: `.schema_page_at::<CalendarPage>("meetups")`.
    #[track_caller]
    pub fn schema_page_at<P: Page>(&self, path: &str) -> AssertableHalogenPage<PageOf<P>> {
        self.component(PageComponent::PagesShow.as_str());
        let actual = self.expect("page.slug").as_str();
        self.check(actual == Some(path), || {
            format!(
                "expected the page at `{path}`, but it's at `{}`",
                actual.unwrap_or_default()
            )
        });
        AssertableHalogenPage {
            page: self.page.clone(),
            status: self.status,
            is_partial: self.is_partial,
            resource: PhantomData,
        }
    }

    /// The AI access that the page shows: the user's own on a page that places
    /// [`AiAccess`](crate::form::AiAccess), such as the profile, or on a user's View page the
    /// access of the user whom the record is, which the resource's policy's `revoke_ai_access` lets
    /// the viewer see. None where the page shows none to the viewer.
    #[track_caller]
    pub fn ai_access(&self) -> Option<schema::props::AiAccessState> {
        let access = self.page.prop("aiAccess").cloned().unwrap_or(Value::Null);
        serde_json::from_value(access)
            .unwrap_or_else(|error| self.fail(format!("the prop `aiAccess` doesn't read as one: {error}")))
    }

    /// The profile's section that deletes the user's account, with the policy's reason when it
    /// refuses them, which [`account_deletion`](crate::Panel::account_deletion) places. None on
    /// another page and in a panel without it.
    #[track_caller]
    pub fn account_deletion(&self) -> Option<schema::props::AccountDeletionState> {
        let deletion = self.page.prop("accountDeletion").cloned().unwrap_or(Value::Null);
        serde_json::from_value(deletion)
            .unwrap_or_else(|error| self.fail(format!("the prop `accountDeletion` doesn't read as one: {error}")))
    }

    /// Reloads the props `props` alone, as a lazy section, a widget or a poll does, and asserts on the
    /// page that it gives.
    pub fn reload_only(&self, props: &[&str]) -> impl Future<Output = Self> + Send + use<R> {
        let reload = self.page.reload_only(props);
        let props = self.page.page().props.clone();
        let is_partial = self.is_partial;
        async move {
            let page = Self {
                page: reload.await,
                status: StatusCode::OK,
                is_partial,
                resource: PhantomData,
            };
            page.assert_contract(Some(props));
            page.assert_props();
            page
        }
    }

    /// Assert that the prop exists.
    #[track_caller]
    pub fn has(&self, path: &str) -> &Self {
        self.check(self.page.prop(path).is_some(), || {
            format!("expected the prop `{path}`, but the page has none")
        })
    }

    /// Assert the number of items in the prop, such as `has_count("records.data", 2)`.
    #[track_caller]
    pub fn has_count(&self, path: &str, count: usize) -> &Self {
        let actual = match self.expect(path) {
            Value::Array(items) => items.len(),
            Value::Object(items) => items.len(),
            other => self.fail(format!("expected `{path}` to hold {count} items, but it's {other}")),
        };
        self.check(actual == count, || {
            format!("expected `{path}` to hold {count} items, but it holds {actual}")
        })
    }

    /// Assert that the prop doesn't exist.
    #[track_caller]
    pub fn missing(&self, path: &str) -> &Self {
        let actual = self.page.prop(path);
        self.check(actual.is_none(), || {
            format!("expected no prop `{path}`, but it's {}", actual.unwrap_or(&Value::Null))
        })
    }

    /// Assert the prop's value.
    #[track_caller]
    pub fn equals(&self, path: &str, expected: impl Serialize) -> &Self {
        let expected = self.json(expected);
        let actual = self.page.prop(path);
        self.check(actual == Some(&expected), || match actual {
            Some(actual) => format!("expected `{path}` to be {expected}, but it's {actual}"),
            None => format!("expected `{path}` to be {expected}, but the page has no such prop"),
        })
    }

    fn form_errors(&self) -> Vec<&str> {
        match self.page.prop("errors").and_then(Value::as_object) {
            Some(errors) => errors.keys().map(String::as_str).collect(),
            None => Vec::new(),
        }
    }

    #[track_caller]
    fn record_abilities(&self, ability: RecordAbility, key: impl Display) -> (String, &'static str, Vec<&str>) {
        let key = key.to_string();
        let ability = match ability {
            RecordAbility::View => "view",
            RecordAbility::Update => "update",
            RecordAbility::Delete => "delete",
            RecordAbility::Restore | RecordAbility::ForceDelete => self.fail(format!(
                "the list's `can` prop holds `view`, `update` and `delete`, not `{ability:?}`: assert the state of \
                 the `RestoreAction` or the `ForceDeleteAction` on the record instead"
            )),
        };
        let can = match self.page.prop("can").and_then(Value::as_object) {
            Some(can) => can,
            None => self.fail("expected a list page, with the prop `can`".to_owned()),
        };
        let abilities = match can.get(&key).and_then(Value::as_array) {
            Some(abilities) => abilities.iter().filter_map(Value::as_str).collect(),
            None => self.fail(format!(
                "expected the table to show the record `{key}`, but it shows {:?}",
                self.table_record_keys()
            )),
        };
        (key, ability, abilities)
    }

    #[track_caller]
    fn record_actions(&self, key: &str) -> &Map<String, Value> {
        if let Some(rows) = self.page.prop("recordActions").and_then(Value::as_object) {
            return match rows.get(key).and_then(Value::as_object) {
                Some(actions) => actions,
                None => self.fail(format!(
                    "expected the table to show the record `{key}`, but it shows {:?}",
                    self.table_record_keys()
                )),
            };
        }
        let Some(actions) = self.page.prop("actionStates").and_then(Value::as_object) else {
            self.fail("expected a list, edit or View page, with the prop `recordActions` or `actionStates`".to_owned());
        };
        let key_name = self.expect("resource.recordRouteKeyName").as_str().unwrap_or("id");
        let shown = self.expect("record").get(key_name).and_then(key_string);
        self.check(shown.as_deref() == Some(key), || {
            format!(
                "expected the page of the record `{key}`, but it's of `{}`",
                shown.as_deref().unwrap_or_default()
            )
        });
        actions
    }

    #[track_caller]
    fn record_action_state<A: ActionName>(&self, key: &str) -> &Value {
        let actions = self.record_actions(key);
        match actions.get(A::NAME) {
            Some(state) => state,
            None => self.fail(format!(
                "expected the record `{key}` to show the action `{}`, but it shows {:?}",
                A::NAME,
                actions.keys().collect::<Vec<_>>()
            )),
        }
    }

    #[track_caller]
    fn bulk_action<A: ActionName>(&self) -> (bool, bool) {
        let listed = action_names(self.expect("resource.table.toolbarActions")).contains(&A::NAME);
        let allowed = self.expect("bulkActions").as_object().is_some_and(|records| {
            records.values().any(|names| {
                names
                    .as_array()
                    .is_some_and(|names| names.iter().any(|name| name == A::NAME))
            })
        });
        (listed, allowed)
    }

    #[track_caller]
    fn header_actions(&self) -> Vec<&str> {
        action_names(self.expect("headerActions"))
    }

    #[track_caller]
    fn page_actions(&self) -> Vec<&str> {
        let component = Value::String(self.page.page().component.clone());
        let list = match (self.page.prop("page"), self.page.prop("dashboard")) {
            (Some(_), _) => "page.headerActions",
            (None, Some(_)) => "dashboard.headerActions",
            (None, None) if serde_json::from_value::<PageComponent>(component).is_err() => "headerActions",
            (None, None) => {
                self.fail("expected a schema page, with the prop `page`, a dashboard or a custom page".to_owned())
            }
        };
        self.page.prop(list).map(action_names).unwrap_or_default()
    }

    #[track_caller]
    fn page_action_state<A: ActionName>(&self) -> &Value {
        let shown = self.page_actions();
        if !shown.contains(&A::NAME) {
            self.fail(format!(
                "expected the page's header to show the action `{}`, but it shows {shown:?}",
                A::NAME
            ));
        }
        match self.page.prop(&format!("actionStates.{}", A::NAME)) {
            Some(state) => state,
            None => self.fail(format!(
                "expected the page's action `{}` to have a state, but it has none",
                A::NAME
            )),
        }
    }

    #[track_caller]
    fn action<A: ActionName>(&self) -> &Value {
        let lists = [
            "resource.table.recordActions",
            "resource.table.toolbarActions",
            "resource.table.headerActions",
            "headerActions",
            "page.headerActions",
            "dashboard.headerActions",
        ];
        let mut actions = Vec::new();
        for list in lists.into_iter().filter_map(|list| self.page.prop(list)) {
            flatten_actions(list, &mut actions);
        }
        match actions.iter().find(|action| action["name"] == A::NAME) {
            Some(action) => action,
            None => self.fail(format!(
                "expected the page to show the action `{}`, but it shows {:?}",
                A::NAME,
                actions
                    .iter()
                    .filter_map(|action| action["name"].as_str())
                    .collect::<Vec<_>>()
            )),
        }
    }

    #[track_caller]
    fn widget_names(&self) -> Vec<&str> {
        let lists = ["dashboard.widgets", "headerWidgets", "footerWidgets"].map(|list| self.page.prop(list));
        if lists.iter().all(Option::is_none) {
            self.fail("expected the dashboard or a resource's page, with its widgets".to_owned());
        }
        lists.into_iter().flatten().flat_map(component_names).collect()
    }

    #[track_caller]
    fn entry_components(&self) -> &Value {
        match self.page.prop("resource.infolist.components") {
            Some(components) if self.page.page().component == "Halogen/Resources/View" => components,
            _ => self.expect("resource.form.components"),
        }
    }

    #[track_caller]
    fn entry(&self, name: &str) -> (&Value, Option<&str>) {
        let components = self.entry_components();
        match find_entry(components, name, None) {
            Some(found) => found,
            None => {
                let mut names = Vec::new();
                entry_names(components, &mut names);
                self.fail(format!(
                    "expected the page to have the entry `{name}`, but it has {names:?}"
                ))
            }
        }
    }

    #[track_caller]
    fn is_entry_hidden(&self, name: &str) -> bool {
        let mut shown = Vec::new();
        shown_components(self.entry_components(), Some(self.operation()), &mut shown);
        !shown.iter().any(|component| component["name"] == name)
    }

    #[track_caller]
    pub(super) fn submitted_form(&self, operation: Operation) -> Map<String, Value> {
        FormState::new(self.expect("resource.form.components"), operation, self.form_record()).submitted
    }

    pub(super) fn form_record(&self) -> Option<&Map<String, Value>> {
        self.page
            .prop("record")
            .or_else(|| self.page.prop("recordModal.record"))
            .and_then(Value::as_object)
    }

    #[track_caller]
    fn operation(&self) -> Operation {
        match self.page.page().component.as_str() {
            "Halogen/Resources/Edit" => Operation::Edit,
            "Halogen/Resources/View" => Operation::View,
            "Halogen/Resources/Index" if self.page.prop("recordModal.record").is_some() => Operation::Edit,
            "Halogen/Resources/Create" | "Halogen/Resources/Index" => Operation::Create,
            component => self.fail(format!(
                "expected a page of a resource's record or list, but it's `{component}`"
            )),
        }
    }

    #[track_caller]
    fn form_state(&self) -> FormState<'_> {
        FormState::new(
            self.expect("resource.form.components"),
            self.operation(),
            self.form_record(),
        )
    }

    #[track_caller]
    fn table_record_keys(&self) -> Vec<String> {
        let key_name = self.expect("resource.recordRouteKeyName").as_str().unwrap_or("id");
        self.table_records()
            .iter()
            .filter_map(|record| record.get(key_name).and_then(key_string))
            .collect()
    }

    #[track_caller]
    fn table_records(&self) -> &Vec<Value> {
        match self.page.prop("records.data").and_then(Value::as_array) {
            Some(records) => records,
            None => self.fail("expected a list page, with the prop `records.data`".to_owned()),
        }
    }

    #[track_caller]
    fn expect(&self, path: &str) -> &Value {
        match self.page.prop(path) {
            Some(value) => value,
            None => self.fail(format!("expected the prop `{path}`, but the page has none")),
        }
    }

    #[track_caller]
    fn json(&self, value: impl Serialize) -> Value {
        serde_json::to_value(value)
            .unwrap_or_else(|error| self.fail(format!("the expected value doesn't serialize: {error}")))
    }

    // The props that Inertia lists as shared and the contract doesn't name. One that takes a name of the contract's is
    // checked as Halogen's.
    pub(super) fn host_props(&self) -> Vec<&str> {
        let page = self.page.page();
        page.metadata
            .shared_props
            .iter()
            .map(String::as_str)
            .filter(|name| !FRAMEWORK_PROPS.contains(name) && !names_prop(&page.component, name))
            .collect()
    }

    // A reload's props are checked over those of the page that it reloads.
    #[track_caller]
    fn assert_contract(&self, before: Option<Map<String, Value>>) {
        let page = self.page.page();
        let mut props = before.unwrap_or_default();
        props.extend(page.props.iter().map(|(name, value)| (name.clone(), value.clone())));
        let errors = props.remove("errors");
        let host = self.host_props();
        props.retain(|name, _| !FRAMEWORK_PROPS.contains(&name.as_str()) && !host.contains(&name.as_str()));
        let what = format!("the page `{}`", page.component);
        // A partial reload carries the props it asked for; a page of the host's own, outside the
        // panel, has no props of Halogen's, and its partial reload isn't Halogen's to check.
        let wire = match (page.component.starts_with("Halogen/"), self.is_partial) {
            (true, false) => Some(Wire::PageProps(page.component.clone())),
            (true, true) => Some(Wire::PartialPageProps(page.component.clone())),
            (false, false) if props.contains_key("panel") => Some(Wire::PageProps(page.component.clone())),
            (false, _) => None,
        };
        if let Some(wire) = wire {
            let visit = if self.is_partial {
                "a partial reload"
            } else {
                "a full visit: read a partial reload's response with `assert_halogen_partial_reload()`"
            };
            assert_contract(wire, &format!("the props of {what} ({visit})"), &Value::Object(props));
        }
        if let Some(errors) = errors {
            assert_contract(Wire::ValidationErrors, &format!("the errors of {what}"), &errors);
        }
        let flash = Value::Object(
            page.flash
                .iter()
                .map(|(key, value)| (key.clone(), value.clone()))
                .collect(),
        );
        assert_contract(Wire::Flash, &format!("the flash of {what}"), &flash);
    }

    #[track_caller]
    fn assert_props(&self) {
        let page = self.page.page();
        let Ok(component) = serde_json::from_value::<PageComponent>(Value::String(page.component.clone())) else {
            return;
        };
        let host = self.host_props();
        let props = Value::Object(
            page.props
                .iter()
                .filter(|(name, _)| !FRAMEWORK_PROPS.contains(&name.as_str()) && !host.contains(&name.as_str()))
                .map(|(name, value)| (name.clone(), value.clone()))
                .collect(),
        );
        let read = match component {
            PageComponent::AuthLogin => read_props::<AuthLoginProps>(props),
            PageComponent::AuthRequestPasswordReset => read_props::<AuthRequestPasswordResetProps>(props),
            PageComponent::AuthResetPassword => read_props::<AuthResetPasswordProps>(props),
            PageComponent::AuthRegister => read_props::<AuthRegisterProps>(props),
            PageComponent::AuthEmailVerificationPrompt => read_props::<AuthEmailVerificationPromptProps>(props),
            PageComponent::AuthMultiFactorChallenge => read_props::<AuthMultiFactorChallengeProps>(props),
            PageComponent::AuthSetUpRequiredMultiFactorAuthentication => {
                read_props::<AuthSetUpRequiredMultiFactorAuthenticationProps>(props)
            }
            PageComponent::AuthConfirmPassword => read_props::<AuthConfirmPasswordProps>(props),
            PageComponent::OauthAuthorize => read_props::<schema::OauthAuthorizeProps>(props),
            PageComponent::Dashboard => read_props::<DashboardProps>(props),
            PageComponent::Error => read_props::<ErrorProps>(props),
            PageComponent::PagesShow => read_props::<PagesShowProps>(props),
            PageComponent::ResourcesIndex => read_props::<ResourcesIndexProps>(props),
            PageComponent::ResourcesCreate => read_props::<ResourcesCreateProps>(props),
            PageComponent::ResourcesEdit => read_props::<ResourcesEditProps>(props),
            PageComponent::ResourcesView => read_props::<ResourcesViewProps>(props),
            PageComponent::ResourcesRelated => read_props::<ResourcesRelatedProps>(props),
            PageComponent::ActivityIndex => read_props::<ActivityIndexProps>(props),
            PageComponent::ScreensIndex => read_props::<ScreensIndexProps>(props),
            PageComponent::ScreensShow => read_props::<ScreensShowProps>(props),
            page => Err(format!(
                "expected a page whose props this version of halogen knows, not {page}"
            )),
        };
        if let Err(message) = read {
            self.fail(message);
        }
    }

    #[track_caller]
    fn check(&self, holds: bool, message: impl FnOnce() -> String) -> &Self {
        if !holds {
            self.fail(message());
        }
        self
    }

    #[track_caller]
    fn fail(&self, message: String) -> ! {
        panic!("{}\n\n{message}\n\n{}", Summary(self), Props(self))
    }
}

impl<R> Clone for AssertableHalogenPage<R> {
    fn clone(&self) -> Self {
        Self {
            page: self.page.clone(),
            status: self.status,
            is_partial: self.is_partial,
            resource: PhantomData,
        }
    }
}

impl<R> fmt::Debug for AssertableHalogenPage<R> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("AssertableHalogenPage")
            .field("status", &self.status)
            .field("page", &self.page)
            .finish()
    }
}

impl<R> Deref for AssertableHalogenPage<R> {
    type Target = AssertablePage;

    fn deref(&self) -> &AssertablePage {
        &self.page
    }
}

struct Summary<'a, R>(&'a AssertableHalogenPage<R>);

impl<R> Display for Summary<'_, R> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let page = self.0.page.page();
        write!(f, "{}", self.0.status)?;
        let message = page
            .props
            .get("error")
            .and_then(|error| error["message"].as_str())
            .or_else(|| page.flash.get("toasts").and_then(|toasts| toasts[0]["title"].as_str()));
        if let Some(message) = message {
            write!(f, ": {message}")?;
        }
        write!(f, "\n`{}` at {}", page.component, page.url)
    }
}

struct Props<'a, R>(&'a AssertableHalogenPage<R>);

impl<R> Display for Props<'_, R> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let props: Map<String, Value> = self
            .0
            .page
            .page()
            .props
            .iter()
            .filter(|(name, _)| !REDACTED_PROPS.contains(&name.as_str()))
            .map(|(name, value)| (name.clone(), value.clone()))
            .collect();
        write!(
            f,
            "props, without {}:\n{:#}",
            REDACTED_PROPS.join(", "),
            Value::Object(props)
        )
    }
}

fn component_names(components: &Value) -> Vec<&str> {
    components
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|component| component["name"].as_str())
        .collect()
}

fn read_props<P: DeserializeOwned>(props: Value) -> Result<(), String> {
    serde_json::from_value::<P>(props).map(drop).map_err(|error| {
        let name = type_name::<P>().rsplit("::").next().unwrap_or_default();
        format!("expected the page's props as `{name}` names them, but {error}")
    })
}

fn is_slug_of(actual: &str, slug: &str, is_nested: bool) -> bool {
    if is_nested {
        parse_record_page_path(actual).is_some_and(|(_, _, nested)| nested == slug)
    } else {
        actual == slug
    }
}
