use std::any::type_name;
use std::collections::HashSet;
use std::fmt::{self, Display};
use std::marker::PhantomData;
use std::ops::Deref;

use laravel::http::StatusCode;
use laravel::inertia::AssertablePage;
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::{Map, Value};

use super::WidgetData;
use crate::action::{ActionName, UrlAction};
use crate::schema::props::{
    ActivityIndexProps, AuthConfirmPasswordProps, AuthEmailVerificationPromptProps, AuthLoginProps,
    AuthMultiFactorChallengeProps, AuthRegisterProps, AuthRequestPasswordResetProps, AuthResetPasswordProps,
    AuthSetUpRequiredMultiFactorAuthenticationProps, DashboardProps, ErrorProps, PagesShowProps, ResourcesCreateProps,
    ResourcesEditProps, ResourcesIndexProps, ResourcesRelatedProps, ResourcesViewProps, SavedView, SavedViews,
};
use crate::schema::{self, Color, Expr, Operation, Outcome, PageComponent, Status};
use crate::widgets::{self, Widget};
use crate::{IntoModelColumns, ModelColumn, ModelResource, Notification, RecordAbility, Resource};

/// The props that a failed assertion leaves out of the page it prints: the translation catalog, the
/// panel's config and the document's head, which every page shares.
const REDACTED_PROPS: [&str; 3] = ["translations", "panel", "head"];

/// The props that the framework adds to every page, besides Halogen's: the validation errors and
/// the document's head, under the head's default prop.
const FRAMEWORK_PROPS: [&str; 2] = ["errors", "head"];

/// A page that Halogen rendered, such as a resource's list or edit page. Each assertion panics when
/// it fails, with the response's status, the error's or the toast's message, the page's component
/// and URL first, then what it expected, then the page's own props.
///
/// Reading a page of Halogen's, a [`PageComponent`], asserts that its props are those that its
/// props type in `halogen::schema::props` names, such as `ResourcesIndexProps`, with no other: a
/// key renamed on the server or in the props type fails the test that reads the page, as it fails
/// the renderer's type check. A partial reload's page holds the props it asked for.
///
/// [`resource::<PostResource>()`](Self::resource) asserts the page's resource and types the page by
/// it, `R`, so that the assertions that name its model's columns take them typed:
/// `assert_table_column_exists(Post::title)`. The page dereferences to the framework's
/// `AssertablePage` for the other Inertia assertions, and repeats the common ones so that they
/// chain with Halogen's: `.equals(…)`, `.has(…)`.
pub struct AssertableHalogenPage<R = ()> {
    page: AssertablePage,
    status: StatusCode,
    resource: PhantomData<fn() -> R>,
}

impl AssertableHalogenPage {
    /// Reads `page`, asserting that a page of Halogen's has its [`PageComponent`]'s props.
    #[track_caller]
    pub(super) fn new(page: AssertablePage, status: StatusCode) -> Self {
        let page = Self::unchecked(page, status);
        page.assert_props();
        page
    }

    fn unchecked(page: AssertablePage, status: StatusCode) -> Self {
        Self {
            page,
            status,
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
    /// the assertions on its table and form then take: `.resource::<PostResource>()`.
    #[track_caller]
    pub fn resource<S>(&self) -> AssertableHalogenPage<S>
    where
        S: Resource<S::User> + ModelResource + Default,
    {
        let slug = S::default().slug().to_owned();
        let actual = self.expect("resource.slug").as_str();
        self.check(actual == Some(slug.as_str()), || {
            format!(
                "expected the page of the `{slug}` resource, but it's of `{}`",
                actual.unwrap_or_default()
            )
        });
        AssertableHalogenPage {
            page: self.page.clone(),
            status: self.status,
            resource: PhantomData,
        }
    }

    /// Assert that the table shows the records whose route keys are `keys`: ids, or slugs when the
    /// model's route key is a slug.
    #[track_caller]
    pub fn assert_can_see_table_records(&self, keys: impl IntoIterator<Item = impl Display>) -> &Self {
        let shown = self.table_record_keys();
        for key in keys.into_iter().map(|key| key.to_string()) {
            self.check(shown.contains(&key), || {
                format!("expected the table to show the record `{key}`, but it shows {shown:?}")
            });
        }
        self
    }

    /// Assert that the table doesn't show the records whose route keys are `keys`.
    #[track_caller]
    pub fn assert_can_not_see_table_records(&self, keys: impl IntoIterator<Item = impl Display>) -> &Self {
        let shown = self.table_record_keys();
        for key in keys.into_iter().map(|key| key.to_string()) {
            self.check(!shown.contains(&key), || {
                format!("expected the table not to show the record `{key}`, but it shows {shown:?}")
            });
        }
        self
    }

    /// Assert the number of records that the table matches, which is the paginator's `total`.
    /// Simple and cursor pagination don't count the records, so on those tables it's the number of
    /// rows on the page.
    #[track_caller]
    pub fn assert_count_table_records(&self, count: usize) -> &Self {
        let actual = match self.page.prop("records.total").and_then(Value::as_u64) {
            Some(total) => total as usize,
            None => self.table_records().len(),
        };
        self.check(actual == count, || {
            format!("expected the table to have {count} records, but it has {actual}")
        })
    }

    /// Assert that the resource's table has the filter `name`, which reads `filter[name]`: a column's
    /// filter is named after the column, a relationship's after the relation, and a `QueryFilter`
    /// as it is constructed.
    #[track_caller]
    pub fn assert_table_filter_exists(&self, name: &str) -> &Self {
        let names = component_names(self.expect("resource.table.filters"));
        self.check(names.contains(&name), || {
            format!("expected the table to have the filter `{name}`, but it has {names:?}")
        })
    }

    /// Assert that the resource's form has the field `name`, inside a layout component or not.
    #[track_caller]
    pub fn assert_form_field_exists(&self, name: &str) -> &Self {
        self.form_field(name);
        self
    }

    /// Assert that the resource's form has no field `name`, such as one that `visible_to` leaves out
    /// for the user.
    #[track_caller]
    pub fn assert_form_field_does_not_exist(&self, name: &str) -> &Self {
        let found = find_field(self.expect("resource.form.components"), name).is_some();
        self.check(!found, || {
            format!("expected the form not to have the field `{name}`, but it has")
        })
    }

    /// Assert that the page hides its form's field `name`: `hidden_on` hides it, or a layout around
    /// it, on the page's operation, or its `visible_when` or `hidden_when` does over the values that
    /// the page starts the form with, the record's or the fields' defaults. The field must be in the
    /// form; one that `visible_to` leaves out isn't (see
    /// [`assert_form_field_does_not_exist`](Self::assert_form_field_does_not_exist)).
    #[track_caller]
    pub fn assert_form_field_hidden(&self, name: &str) -> &Self {
        self.form_field(name);
        let form = self.form_state();
        self.check(form.is_hidden(name), || {
            format!(
                "expected the form to hide the field `{name}` on the {} page, but it shows it",
                form.operation.as_str()
            )
        })
    }

    /// Assert that the page shows its form's field `name`, as
    /// [`assert_form_field_hidden`](Self::assert_form_field_hidden) asserts the opposite.
    #[track_caller]
    pub fn assert_form_field_visible(&self, name: &str) -> &Self {
        self.form_field(name);
        let form = self.form_state();
        self.check(!form.is_hidden(name), || {
            format!(
                "expected the form to show the field `{name}` on the {} page, but it hides it",
                form.operation.as_str()
            )
        })
    }

    /// Assert that the page shows its form's field `name` disabled: `disabled` or `disabled_on`
    /// disables it, or its `disabled_when` does over the values that the page starts the form with.
    #[track_caller]
    pub fn assert_form_field_disabled(&self, name: &str) -> &Self {
        self.form_field(name);
        let form = self.form_state();
        self.check(form.is_disabled(name), || {
            format!(
                "expected the form to disable the field `{name}` on the {} page, but it doesn't",
                form.operation.as_str()
            )
        })
    }

    /// Assert that the page doesn't disable its form's field `name`, as
    /// [`assert_form_field_disabled`](Self::assert_form_field_disabled) asserts the opposite.
    #[track_caller]
    pub fn assert_form_field_enabled(&self, name: &str) -> &Self {
        self.form_field(name);
        let form = self.form_state();
        self.check(!form.is_disabled(name), || {
            format!(
                "expected the form to enable the field `{name}` on the {} page, but it disables it",
                form.operation.as_str()
            )
        })
    }

    /// Assert that the page shows its form's field `name` read-only, as `read_only` does, or
    /// `editable_by` for a user whom the policy doesn't let change it.
    #[track_caller]
    pub fn assert_form_field_read_only(&self, name: &str) -> &Self {
        let read_only = self.form_field(name)["readOnly"] == true;
        self.check(read_only, || {
            format!("expected the form's field `{name}` to be read-only, but it isn't")
        })
    }

    /// Assert that the page shows no validation error.
    #[track_caller]
    pub fn assert_has_no_form_errors(&self) -> &Self {
        let errors = self.form_errors();
        self.check(errors.is_empty(), || {
            format!("expected the form to have no errors, but it has errors on {errors:?}")
        })
    }

    /// Assert that the infolist of a View page, or the form of another page, has the entry `name`, the
    /// name of its column, as `title`, of its relationship's column, as `user__name`, or of its
    /// `TextEntry::state`.
    #[track_caller]
    pub fn assert_infolist_entry_exists(&self, name: &str) -> &Self {
        self.entry(name);
        self
    }

    /// Assert that the page hides the entry `name`: `hidden_on` or `visible_on` leaves it out of the
    /// page's operation, or a layout around it, so that the page receives nothing of it.
    #[track_caller]
    pub fn assert_infolist_entry_hidden(&self, name: &str) -> &Self {
        self.entry(name);
        self.check(self.is_entry_hidden(name), || {
            format!("expected the page to hide the entry `{name}`, but it shows it")
        })
    }

    /// Assert that the page shows the entry `name` with the state `expected`, as the record's value
    /// of the column or the entry's `state` gives it. A lazy section's entries load once it shows,
    /// apart from the page: assert on the page that `reload_only(&["lazyEntries.activity"])` gives,
    /// at `lazyEntries.activity.values.<name>`.
    #[track_caller]
    pub fn assert_infolist_entry_state(&self, name: &str, expected: impl Serialize) -> &Self {
        if let (_, Some(section)) = self.entry(name) {
            self.fail(format!(
                "expected the state of the entry `{name}`, whose lazy section loads once it shows: assert on \
                 `lazyEntries.{section}.values.{name}` of `reload_only(&[\"lazyEntries.{section}\"])`"
            ));
        }
        self.check(!self.is_entry_hidden(name), || {
            format!("expected the page to show the entry `{name}`, but it hides it")
        });
        let expected = self.json(expected);
        let actual = self.page.prop(&format!("record.{name}"));
        self.check(actual == Some(&expected), || {
            format!(
                "expected the entry `{name}` to show {expected}, but it shows {}",
                actual.map_or_else(|| "nothing".to_owned(), Value::to_string)
            )
        })
    }

    /// Assert that the list lets the user `ability` the record whose route key is `key`, as its
    /// `can` prop tells the table: the policy allows it.
    #[track_caller]
    pub fn assert_record_allowed(&self, ability: RecordAbility, key: impl Display) -> &Self {
        let (key, ability, abilities) = self.record_abilities(ability, key);
        self.check(abilities.contains(&ability), || {
            format!("expected the user to be allowed to {ability} the record `{key}`, but they may {abilities:?}")
        })
    }

    /// Assert that the list doesn't let the user `ability` the record whose route key is `key`: the
    /// policy forbids it, so the request would be denied.
    #[track_caller]
    pub fn assert_record_forbidden(&self, ability: RecordAbility, key: impl Display) -> &Self {
        let (key, ability, abilities) = self.record_abilities(ability, key);
        self.check(!abilities.contains(&ability), || {
            format!("expected the user to be forbidden to {ability} the record `{key}`, but they may {abilities:?}")
        })
    }

    /// Assert that the record whose route key is `key` shows the action `A`, enabled or not: a row
    /// of the list, or the record of an edit or View page, whose header shows its actions.
    #[track_caller]
    pub fn assert_record_action_visible<A: ActionName>(&self, key: impl Display) -> &Self {
        let key = key.to_string();
        let actions = self.record_actions(&key);
        self.check(actions.contains_key(A::NAME), || {
            format!(
                "expected the record `{key}` to show the action `{}`, but it shows {:?}",
                A::NAME,
                actions.keys().collect::<Vec<_>>()
            )
        })
    }

    /// Assert that the record whose route key is `key` hides the action `A`: its `visible` closure,
    /// its policy or the user's authorization hides it.
    #[track_caller]
    pub fn assert_record_action_hidden<A: ActionName>(&self, key: impl Display) -> &Self {
        let key = key.to_string();
        let actions = self.record_actions(&key);
        self.check(!actions.contains_key(A::NAME), || {
            format!(
                "expected the record `{key}` to hide the action `{}`, but it shows it",
                A::NAME
            )
        })
    }

    /// Assert that the record whose route key is `key` shows the action `A` disabled, with `tooltip`
    /// on it, or none: its `disabled` closure disables it, or its policy does once
    /// `authorization_tooltip` shows the denial's message.
    #[track_caller]
    pub fn assert_record_action_disabled<A: ActionName>(&self, key: impl Display, tooltip: Option<&str>) -> &Self {
        let key = key.to_string();
        let state = self.record_action_state::<A>(&key);
        self.check(state["disabled"] == true, || {
            format!(
                "expected the record `{key}` to disable the action `{}`, but it doesn't",
                A::NAME
            )
        });
        let actual = state["tooltip"].as_str();
        self.check(actual == tooltip, || {
            format!(
                "expected the action `{}` of the record `{key}` to have the tooltip {tooltip:?}, but it has {actual:?}",
                A::NAME
            )
        })
    }

    /// Assert that the record whose route key is `key` shows the action `A` enabled.
    #[track_caller]
    pub fn assert_record_action_enabled<A: ActionName>(&self, key: impl Display) -> &Self {
        let key = key.to_string();
        let state = self.record_action_state::<A>(&key);
        self.check(state["disabled"] != true, || {
            format!(
                "expected the record `{key}` to enable the action `{}`, but it disables it",
                A::NAME
            )
        })
    }

    /// Assert that the record whose route key is `key` shows the URL action `action`, the resource's
    /// own, as `open_original()` gives it, opening `url`.
    #[track_caller]
    pub fn assert_record_action_has_url<M>(&self, action: &UrlAction<M>, key: impl Display, url: &str) -> &Self {
        let key = key.to_string();
        let actions = self.record_actions(&key);
        let actual = actions.get(&action.name).map(|state| &state["url"]);
        self.check(actual.and_then(Value::as_str) == Some(url), || match actual {
            Some(actual) => format!(
                "expected the action `{}` of the record `{key}` to open `{url}`, but it opens {actual}",
                action.name
            ),
            None => format!(
                "expected the record `{key}` to show the action `{}`, but it shows {:?}",
                action.name,
                actions.keys().collect::<Vec<_>>()
            ),
        })
    }

    /// Assert that the list offers the bulk action `A` on the selected records: its toolbar holds
    /// `A`, in a group or not, and a record of the page allows it.
    #[track_caller]
    pub fn assert_bulk_action_visible<A: ActionName>(&self) -> &Self {
        let (listed, allowed) = self.bulk_action::<A>();
        self.check(listed && allowed, || match listed {
            true => format!(
                "expected a record of the page to allow the bulk action `{}`, but none does",
                A::NAME
            ),
            false => format!(
                "expected the table's toolbar to hold the bulk action `{}`, but it holds {:?}",
                A::NAME,
                action_names(self.expect("resource.table.toolbarActions"))
            ),
        })
    }

    /// Assert that the list doesn't offer the bulk action `A`: no record of the page allows it.
    #[track_caller]
    pub fn assert_bulk_action_hidden<A: ActionName>(&self) -> &Self {
        let (listed, allowed) = self.bulk_action::<A>();
        self.check(!(listed && allowed), || {
            format!(
                "expected the list not to offer the bulk action `{}`, but a record allows it",
                A::NAME
            )
        })
    }

    /// Assert that the header of a resource's page shows the action `A`, such as `DeleteAction` on the
    /// edit page, or a resource action on the list: the policy lets the user run it, on the page's
    /// record when it has one.
    #[track_caller]
    pub fn assert_header_action_visible<A: ActionName>(&self) -> &Self {
        let shown = self.header_actions();
        self.check(shown.contains(&A::NAME), || {
            format!(
                "expected the page's header to show the action `{}`, but it shows {shown:?}",
                A::NAME
            )
        })
    }

    /// Assert that the header of a resource's page hides the action `A`.
    #[track_caller]
    pub fn assert_header_action_hidden<A: ActionName>(&self) -> &Self {
        let shown = self.header_actions();
        self.check(!shown.contains(&A::NAME), || {
            format!(
                "expected the page's header to hide the action `{}`, but it shows it",
                A::NAME
            )
        })
    }

    /// Assert that the header of a page, schema, custom or dashboard, shows its action `A`, a
    /// `PageAction` of the page that the user may run.
    #[track_caller]
    pub fn assert_page_action_visible<A: ActionName>(&self) -> &Self {
        let shown = self.page_actions();
        self.check(shown.contains(&A::NAME), || {
            format!(
                "expected the page's header to show the action `{}`, but it shows {shown:?}",
                A::NAME
            )
        })
    }

    /// Assert that the header of a page, schema, custom or dashboard, hides its action `A`: the action's
    /// `authorize` denies the user, or its `visible` hides it.
    #[track_caller]
    pub fn assert_page_action_hidden<A: ActionName>(&self) -> &Self {
        let shown = self.page_actions();
        self.check(!shown.contains(&A::NAME), || {
            format!(
                "expected the page's header to hide the action `{}`, but it shows it",
                A::NAME
            )
        })
    }

    /// Assert the label of the action `A`, wherever the page shows it: the table's record or bulk
    /// actions, or the header's.
    #[track_caller]
    pub fn assert_action_has_label<A: ActionName>(&self, label: &str) -> &Self {
        let actual = self.action::<A>()["label"].as_str();
        self.check(actual == Some(label), || {
            format!(
                "expected the action `{}` to be labelled {label:?}, but it's {actual:?}",
                A::NAME
            )
        })
    }

    /// Assert the color of the action `A`, as [`assert_action_has_label`](Self::assert_action_has_label)
    /// finds it.
    #[track_caller]
    pub fn assert_action_has_color<A: ActionName>(&self, color: Color) -> &Self {
        let expected = self.json(color);
        let actual = &self.action::<A>()["color"];
        self.check(*actual == expected, || {
            format!("expected the action `{}` to be {expected}, but it's {actual}", A::NAME)
        })
    }

    /// Assert the status and the title of a notification that the page shows as a toast, such as
    /// `assert_notified(Status::Success, "Post saved")`, whatever its body and actions, which
    /// [`assert_notification`](Self::assert_notification) checks. A write flashes its notifications
    /// for the page it redirects to.
    #[track_caller]
    pub fn assert_notified(&self, status: Status, title: &str) -> &Self {
        let toasts = self.toasts();
        let shown = toasts
            .iter()
            .any(|toast| toast["status"] == self.json(status) && toast["title"] == title);
        self.check(shown, || {
            format!(
                "expected the {status:?} toast {title:?}, but the page shows {}",
                Value::from(toasts.clone())
            )
        })
    }

    /// Assert a whole notification that the page shows as a toast: its title, body, status, color and
    /// actions.
    #[track_caller]
    pub fn assert_notification(&self, notification: impl Into<Notification>) -> &Self {
        let expected = self.json(schema::Notification::from(notification.into()));
        let toasts = self.toasts();
        self.check(toasts.contains(&expected), || {
            format!(
                "expected the toast {expected}, but the page shows {}",
                Value::from(toasts.clone())
            )
        })
    }

    /// Assert that the page shows no toast: the write it followed notified nobody.
    #[track_caller]
    pub fn assert_not_notified(&self) -> &Self {
        let toasts = self.toasts();
        self.check(toasts.is_empty(), || {
            format!("expected no toast, but the page shows {}", Value::from(toasts.clone()))
        })
    }

    /// Assert that the action that the page followed halted: it went back to the page with a danger
    /// toast, which keeps its modal open with what the user entered. Its `handle` failed with a
    /// client error, such as `laravel::abort_with(409, "..")`, which rolled its writes back, or its
    /// result is `ActionResult::danger`.
    #[track_caller]
    pub fn assert_action_halted(&self) -> &Self {
        let toasts = self.toasts();
        let halted = toasts.iter().any(|toast| toast["status"] == "danger");
        self.check(halted, || {
            format!(
                "expected the action to halt with a danger toast, but the page shows {}",
                Value::from(toasts.clone())
            )
        })
    }

    /// Assert that the run that the page followed did part of its work: its toast is a warning, as
    /// an `ActionResult::partial`'s is, or a bulk action's that ran on some of its records but not
    /// on all.
    #[track_caller]
    pub fn assert_partial(&self) -> &Self {
        let toasts = self.toasts();
        let partial = toasts.iter().any(|toast| toast["status"] == "warning");
        self.check(partial, || {
            format!(
                "expected the run to report that it did part of its work with a warning toast, but the page shows {}",
                Value::from(toasts.clone())
            )
        })
    }

    /// Assert what the bulk action's run that the page followed did with the selected record whose
    /// route key is `key`: `assert_outcome(post.id, Outcome::Rejected)`.
    #[track_caller]
    pub fn assert_outcome(&self, key: impl Display, outcome: Outcome) -> &Self {
        let key = key.to_string();
        let records = self.bulk_outcome().records;
        let actual = records
            .iter()
            .find(|record| record.key == key)
            .map(|record| record.outcome);
        self.check(actual == Some(outcome), || match actual {
            Some(actual) => format!("expected the record `{key}` to be {outcome:?}, but it's {actual:?}"),
            None => format!("expected the record `{key}` to be {outcome:?}, but the run didn't select it"),
        })
    }

    /// How the bulk action's run that the page followed went on each selected record, in the order
    /// of the selection, with its title and its reason.
    ///
    /// # Panics
    ///
    /// When the page didn't follow a bulk action's run.
    #[track_caller]
    pub fn bulk_outcome(&self) -> schema::BulkOutcome {
        let Some(outcome) = self.page.page().flash.get("bulkOutcome") else {
            panic!("expected the page to follow a bulk action's run, but its flash has no `bulkOutcome`");
        };
        serde_json::from_value(outcome.clone())
            .unwrap_or_else(|error| panic!("the flash's `bulkOutcome` doesn't read as one: {error}"))
    }

    /// The URL that the "Undo" under the toast of an [undoable](crate::ActionDefinition::undoable)
    /// run posts to, or the "Restore" under the toast of a delete of several records that a resource
    /// soft-deletes, which a test posts to as the user who ran it to undo the run:
    /// `app.post(&undo).acting_as(&moderator)`.
    ///
    /// # Panics
    ///
    /// When no toast that the page shows offers an undo.
    #[track_caller]
    pub fn undo_url(&self) -> String {
        self.toast_action_url("undo")
    }

    /// The URL that the action named `name` under one of the page's toasts posts to, such as the
    /// `restore` that a soft-deleting resource's delete offers (see
    /// [`ActionResult::undo`](crate::ActionResult::undo)).
    ///
    /// # Panics
    ///
    /// When no toast that the page shows has such an action that posts.
    #[track_caller]
    pub fn toast_action_url(&self, name: &str) -> String {
        let toasts = self.toasts();
        match self
            .toast_action(name)
            .and_then(|action| action["runUrl"].as_str().map(str::to_owned))
        {
            Some(url) => url,
            None => self.fail(format!(
                "expected a toast whose action `{name}` posts, but the page shows {}",
                Value::from(toasts.clone())
            )),
        }
    }

    /// Asserts that no toast that the page shows has an action named `name`.
    ///
    /// # Panics
    ///
    /// When one does.
    #[track_caller]
    pub fn assert_no_toast_action(&self, name: &str) -> &Self {
        if self.toast_action(name).is_some() {
            self.fail(format!(
                "expected no toast with the action `{name}`, but the page shows {}",
                Value::from(self.toasts().clone())
            ));
        }
        self
    }

    fn toast_action(&self, name: &str) -> Option<Value> {
        self.toasts()
            .iter()
            .filter_map(|toast| toast["actions"].as_array())
            .flatten()
            .find(|action| action["name"] == name)
            .cloned()
    }

    /// The user's saved views of the list, as its Views menu lists them, each with its state through
    /// the table's whitelist, and whether the user may share theirs.
    ///
    /// # Panics
    ///
    /// When the list has no Views menu: its panel keeps no saved views, or its table is
    /// [`without_saved_views`](crate::table::Table::without_saved_views).
    #[track_caller]
    pub fn saved_views(&self) -> SavedViews {
        let views = self.expect("savedViews");
        if views.is_null() {
            self.fail("expected the list to have a Views menu, but its `savedViews` is null".to_owned());
        }
        serde_json::from_value(views.clone())
            .unwrap_or_else(|error| self.fail(format!("the prop `savedViews` doesn't read as one: {error}")))
    }

    /// The view named `name` among the user's saved views of the list.
    ///
    /// # Panics
    ///
    /// When the list has no Views menu, or the user may not apply a view of that name.
    #[track_caller]
    pub fn saved_view(&self, name: &str) -> SavedView {
        let views = self.saved_views().views;
        let names: Vec<&str> = views.iter().map(|view| view.name.as_str()).collect();
        match views.iter().find(|view| view.name == name) {
            Some(view) => view.clone(),
            None => self.fail(format!(
                "expected the saved view `{name}`, but the user's are {names:?}"
            )),
        }
    }

    /// Assert that the user may not apply a saved view named `name`: it is another user's, and
    /// private, or it is gone.
    #[track_caller]
    pub fn assert_saved_view_missing(&self, name: &str) -> &Self {
        let views = self.saved_views().views;
        self.check(views.iter().all(|view| view.name != name), || {
            format!("expected no saved view `{name}`, but the user may apply it")
        })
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

    /// The notifications that the page shows as toasts, in the order they were sent.
    fn toasts(&self) -> Vec<Value> {
        match self.page.page().flash.get("toasts") {
            Some(Value::Array(toasts)) => toasts.clone(),
            _ => Vec::new(),
        }
    }

    /// Assert that the page shows the widget `W`: the dashboard's or a resource page's, which its
    /// `can_view` and its table's resource let the user see.
    #[track_caller]
    pub fn assert_widget_visible<W: Widget>(&self) -> &Self {
        let name = widgets::name::<W>();
        let shown = self.widget_names();
        self.check(shown.contains(&name.as_str()), || {
            format!("expected the page to show the widget `{name}`, but it shows {shown:?}")
        })
    }

    /// Assert that the page hides the widget `W` from the user, who then receives nothing of it.
    #[track_caller]
    pub fn assert_widget_hidden<W: Widget>(&self) -> &Self {
        let name = widgets::name::<W>();
        let shown = self.widget_names();
        self.check(!shown.contains(&name.as_str()), || {
            format!("expected the page to hide the widget `{name}`, but it shows it")
        });
        self.missing(&widgets::prop_name(&name))
    }

    /// What the widget `W` shows on the page, typed by its content: a `StatsOverview` for a
    /// `StatsOverviewWidget`, a `Chart` for a `ChartWidget`, and a custom widget's own props. A
    /// widget's data loads right after the page, which this reloads it for, unless it is eager.
    ///
    /// # Panics
    ///
    /// When the page doesn't show the widget, or its data failed.
    #[track_caller]
    pub fn widget_data<W>(&self) -> impl Future<Output = <W::Content as WidgetData>::Data> + use<'_, R, W>
    where
        W: Widget,
        W::Content: WidgetData,
    {
        self.assert_widget_visible::<W>();
        let prop = widgets::prop_name(&widgets::name::<W>());
        let reload = match self.page.prop(&prop) {
            Some(_) => None,
            None => Some(self.reload_only(&[&prop])),
        };
        async move {
            let reloaded = match reload {
                Some(reload) => Some(reload.await),
                None => None,
            };
            let page = reloaded.as_ref().unwrap_or(self);
            let data = page.expect(&prop).clone();
            serde_json::from_value(data)
                .unwrap_or_else(|error| page.fail(format!("expected the data of the widget in `{prop}`: {error}")))
        }
    }

    /// The form field `name`, with its props, such as `field["maxLength"]`. Fields inside layout
    /// components are found too.
    ///
    /// # Panics
    ///
    /// Panics when the form has no such field.
    #[track_caller]
    pub fn form_field(&self, name: &str) -> &Value {
        let components = self.expect("resource.form.components");
        match find_field(components, name) {
            Some(field) => field,
            None => {
                let mut names = Vec::new();
                field_names(components, &mut names);
                self.fail(format!(
                    "expected the form to have the field `{name}`, but it has {names:?}"
                ))
            }
        }
    }

    /// Reloads the props `props` alone, as a lazy section, a widget or a poll does, and asserts on the
    /// page that it gives.
    pub fn reload_only(&self, props: &[&str]) -> impl Future<Output = Self> + Send + use<R> {
        let reload = self.page.reload_only(props);
        async move {
            let page = Self {
                page: reload.await,
                status: StatusCode::OK,
                resource: PhantomData,
            };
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

    /// The names of the fields that the page's `errors` prop has a validation error on.
    fn form_errors(&self) -> Vec<&str> {
        match self.page.prop("errors").and_then(Value::as_object) {
            Some(errors) => errors.keys().map(String::as_str).collect(),
            None => Vec::new(),
        }
    }

    /// The record's route key, the ability's name and what the user may do to the record, from
    /// the list's `can` prop.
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

    /// The states of the actions that the record whose route key is `key` shows, by name: a row's
    /// on a list page, or the record's on an edit or View page.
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

    /// The state of the action `A` on the record whose route key is `key`, which must show it.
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

    /// Whether the table's toolbar holds the bulk action `A`, and whether a record of the page
    /// allows it.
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

    /// The names of the actions that the header of an edit or View page shows: those that have a
    /// state on the record.
    #[track_caller]
    fn header_actions(&self) -> Vec<&str> {
        let states = self.expect("actionStates");
        action_names(self.expect("headerActions"))
            .into_iter()
            .filter(|name| states.get(name).is_some())
            .collect()
    }

    /// The names of the actions that the header of a schema page or a custom page shows, which
    /// leaves them out when the user may run none.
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

    /// The action `A` as the page's table or header lists it.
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

    /// The names of the widgets that the page shows: the dashboard's, or a resource page's header
    /// and footer widgets.
    #[track_caller]
    fn widget_names(&self) -> Vec<&str> {
        let lists = ["dashboard.widgets", "headerWidgets", "footerWidgets"].map(|list| self.page.prop(list));
        if lists.iter().all(Option::is_none) {
            self.fail("expected the dashboard or a resource's page, with its widgets".to_owned());
        }
        lists.into_iter().flatten().flat_map(component_names).collect()
    }

    /// The components of the page that hold its entries: a View page's infolist, or else the form.
    #[track_caller]
    fn entry_components(&self) -> &Value {
        match self.page.prop("resource.infolist.components") {
            Some(components) if self.page.page().component == "Halogen/Resources/View" => components,
            _ => self.expect("resource.form.components"),
        }
    }

    /// The entry `name`, and the key of the lazy section that loads its state, if any.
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

    /// Whether the page hides the entry `name`.
    #[track_caller]
    fn is_entry_hidden(&self, name: &str) -> bool {
        let mut shown = Vec::new();
        shown_components(self.entry_components(), self.operation(), &mut shown);
        !shown.iter().any(|component| component["name"] == name)
    }

    /// What the page's form would submit on `operation`'s page started with the page's record, once
    /// its fields' conditions settle: the record's values that the fields of that page write.
    #[track_caller]
    pub(super) fn submitted_form(&self, operation: Operation) -> Map<String, Value> {
        FormState::new(self.expect("resource.form.components"), operation, self.form_record()).submitted
    }

    /// The record that the page's form starts from: the record page's, or the one that a simple
    /// resource's list opens its modal on.
    pub(super) fn form_record(&self) -> Option<&Map<String, Value>> {
        self.page
            .prop("record")
            .or_else(|| self.page.prop("recordModal.record"))
            .and_then(Value::as_object)
    }

    /// The operation of the page: the list carries the form as the create page shows it, or as a
    /// simple resource's edit modal shows it on the record it opens on.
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

    /// The page's form as the page starts it, for the assertions on its fields' states.
    #[track_caller]
    fn form_state(&self) -> FormState<'_> {
        FormState::new(
            self.expect("resource.form.components"),
            self.operation(),
            self.form_record(),
        )
    }

    /// The route keys of the records the table shows.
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

    /// Asserts that the props of a page of Halogen's are those that its [`PageComponent`]'s props
    /// type names, besides the framework's. A host's own page has props of its own.
    #[track_caller]
    fn assert_props(&self) {
        let page = self.page.page();
        let Ok(component) = serde_json::from_value::<PageComponent>(Value::String(page.component.clone())) else {
            return;
        };
        let props = Value::Object(
            page.props
                .iter()
                .filter(|(name, _)| !FRAMEWORK_PROPS.contains(&name.as_str()))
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
            PageComponent::OAuthAuthorize => read_props::<schema::OAuthAuthorizeProps>(props),
            PageComponent::Dashboard => read_props::<DashboardProps>(props),
            PageComponent::Error => read_props::<ErrorProps>(props),
            PageComponent::PagesShow => read_props::<PagesShowProps>(props),
            PageComponent::ResourcesIndex => read_props::<ResourcesIndexProps>(props),
            PageComponent::ResourcesCreate => read_props::<ResourcesCreateProps>(props),
            PageComponent::ResourcesEdit => read_props::<ResourcesEditProps>(props),
            PageComponent::ResourcesView => read_props::<ResourcesViewProps>(props),
            PageComponent::ResourcesRelated => read_props::<ResourcesRelatedProps>(props),
            PageComponent::ActivityIndex => read_props::<ActivityIndexProps>(props),
        };
        if let Err(message) = read {
            self.fail(message);
        }
    }

    /// Fails with `message` unless `holds`, on the page, which chains on.
    #[track_caller]
    fn check(&self, holds: bool, message: impl FnOnce() -> String) -> &Self {
        if !holds {
            self.fail(message());
        }
        self
    }

    /// Fails with `message`, after what the response was, and before the page's props.
    #[track_caller]
    fn fail(&self, message: String) -> ! {
        panic!("{}\n\n{message}\n\n{}", Summary(self), Props(self))
    }
}

impl<R: ModelResource> AssertableHalogenPage<R> {
    /// Assert that the resource's table has the column of `column`, a column of the resource's model:
    /// `assert_table_column_exists(Post::title)`.
    #[track_caller]
    pub fn assert_table_column_exists<C: ModelColumn<R::Model>>(&self, column: C) -> &Self {
        let name = column.name();
        let names = component_names(self.expect("resource.table.columns"));
        self.check(names.contains(&name), || {
            format!("expected the table to have the column `{name}`, but it has {names:?}")
        })
    }

    /// Assert that the resource's table has the computed column `name`, which
    /// `TextColumn::computed("name", ..)` named, as no column of the model does.
    #[track_caller]
    pub fn assert_computed_column_exists(&self, name: &str) -> &Self {
        let names = component_names(self.expect("resource.table.columns"));
        self.check(names.contains(&name), || {
            format!("expected the table to have the computed column `{name}`, but it has {names:?}")
        })
    }

    /// Assert that the page shows validation errors on the form's fields of `columns`, columns of the
    /// resource's model, as `[Post::title]`, or a tuple to mix their types, as it does after a write
    /// that [`submitted_from`](super::SubmitsHalogenForms::submitted_from) a page redirects back to it.
    #[track_caller]
    pub fn assert_has_form_errors(&self, columns: impl IntoModelColumns<R::Model>) -> &Self {
        let errors = self.form_errors();
        for name in columns.into_names() {
            self.check(errors.contains(&name), || {
                format!("expected the form to have an error on `{name}`, but it has errors on {errors:?}")
            });
        }
        self
    }
}

impl<R> Clone for AssertableHalogenPage<R> {
    fn clone(&self) -> Self {
        Self {
            page: self.page.clone(),
            status: self.status,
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

/// What a failed assertion says of the response first: its status, the error's or the toast's
/// message, and the page's component and URL.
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

/// The page's props as a failed assertion prints them, without those that every page shares.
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

/// A form as its page starts it: the components it shows on the page's operation, and the values
/// that its fields submit once their conditions settle, as the browser resolves them
/// (`packages/core/src/expr.ts`).
struct FormState<'a> {
    operation: Operation,
    components: &'a Value,
    /// The fields that the page shows, inside layouts or not, whose values the form submits.
    fields: Vec<&'a Value>,
    /// The shown fields that `disabled` or `disabled_on` disable on the page.
    disabled: HashSet<&'a str>,
    /// What the form submits once the fields' conditions settle.
    submitted: Map<String, Value>,
    /// The fields whose conditions never settle, which the browser disables.
    unsettled: HashSet<&'a str>,
}

impl<'a> FormState<'a> {
    fn new(components: &'a Value, operation: Operation, record: Option<&Map<String, Value>>) -> Self {
        let mut fields = Vec::new();
        shown_fields(components, operation, &mut fields);
        let values = fields
            .iter()
            .filter_map(|field| {
                let name = field["name"].as_str()?;
                let value = match record {
                    Some(record) => record.get(name),
                    None => field.get("default"),
                };
                Some((name.to_owned(), initial_value(field, value)?))
            })
            .collect();
        let disabled = fields
            .iter()
            .filter(|field| is_disabled_on(field, operation))
            .filter_map(|field| field["name"].as_str())
            .collect();
        let mut form = Self {
            operation,
            components,
            fields,
            disabled,
            submitted: Map::new(),
            unsettled: HashSet::new(),
        };
        form.settle(&values);
        form
    }

    /// Evaluates the fields' conditions until no field's state changes: a hidden or disabled field
    /// submits nothing, nor does a read-only one, which can change the others' conditions. When a
    /// round per field, and one more, leave some field's state still changing, those fields are
    /// unsettled.
    fn settle(&mut self, values: &Map<String, Value>) {
        let read_only: HashSet<&str> = self
            .fields
            .iter()
            .filter(|field| field["readOnly"] == true)
            .filter_map(|field| field["name"].as_str())
            .collect();
        let mut excluded = HashSet::new();
        let mut changed = HashSet::new();
        for _ in 0..=self.fields.len() {
            let locked =
                |name: &str| self.disabled.contains(name) || read_only.contains(name) || excluded.contains(name);
            self.submitted = values
                .iter()
                .filter(|(name, _)| !locked(name))
                .map(|(name, value)| (name.clone(), value.clone()))
                .collect();
            let next: HashSet<&'a str> = self
                .fields
                .iter()
                .filter(|field| {
                    let (hidden, disabled) = conditions(field, &self.submitted);
                    hidden || disabled
                })
                .filter_map(|field| field["name"].as_str())
                .collect();
            if next == excluded {
                return;
            }
            changed = next.symmetric_difference(&excluded).copied().collect();
            excluded = next;
        }
        self.unsettled = changed;
    }

    /// Whether the page hides the component `name`.
    fn is_hidden(&self, name: &str) -> bool {
        let mut shown = Vec::new();
        shown_components(self.components, self.operation, &mut shown);
        match shown.into_iter().find(|component| component["name"] == name) {
            Some(component) => conditions(component, &self.submitted).0,
            None => true,
        }
    }

    /// Whether the page shows the field `name` disabled.
    fn is_disabled(&self, name: &str) -> bool {
        find_field(self.components, name)
            .is_some_and(|field| is_disabled_on(field, self.operation) || conditions(field, &self.submitted).1)
            || self.unsettled.contains(name)
    }
}

/// Whether `component`'s conditions hide it, and whether they disable it, over `values`.
fn conditions(component: &Value, values: &Map<String, Value>) -> (bool, bool) {
    let holds = |prop: &str| {
        component
            .get(prop)
            .map(|expr| match serde_json::from_value::<Expr>(expr.clone()) {
                Ok(expr) => expr.evaluate(values),
                Err(error) => panic!("the `{prop}` of `{}` isn't a condition: {error}", component["name"]),
            })
    };
    (
        holds("visibleWhen") == Some(false) || holds("hiddenWhen") == Some(true),
        holds("disabledWhen") == Some(true),
    )
}

/// Whether `disabled` or `disabled_on` disables `field` on `operation`'s page.
fn is_disabled_on(field: &Value, operation: Operation) -> bool {
    field["disabled"] == true || includes(&field["disabledOn"], operation)
}

/// Whether `operations`, a `hiddenOn` or `disabledOn` prop, includes `operation`.
fn includes(operations: &Value, operation: Operation) -> bool {
    operations
        .as_array()
        .is_some_and(|operations| operations.iter().any(|item| item == operation.as_str()))
}

/// The components that `operation`'s page shows, inside the layouts it shows or not.
fn shown_components<'a>(components: &'a Value, operation: Operation, shown: &mut Vec<&'a Value>) {
    for component in components.as_array().into_iter().flatten() {
        if includes(&component["hiddenOn"], operation) {
            continue;
        }
        shown.push(component);
        shown_components(&component["children"], operation, shown);
    }
}

/// The fields that `operation`'s page shows: the components with a name, other than layouts and
/// entries, which submit nothing.
fn shown_fields<'a>(components: &'a Value, operation: Operation, fields: &mut Vec<&'a Value>) {
    let mut shown = Vec::new();
    shown_components(components, operation, &mut shown);
    fields.extend(shown.into_iter().filter(|component| {
        component["name"].is_string()
            && component.get("children").is_none()
            && !component["component"]
                .as_str()
                .is_some_and(|name| name.ends_with("Entry"))
    }));
}

/// The value a field starts with, as the browser's form store gives it (`initialValue` in
/// `packages/core/src/form-store.ts`): a switch is a boolean, a number input a number, a list a
/// list, a text a string, and no value `null`. A `Hidden` field without a value has none, as it
/// submits nothing.
fn initial_value(field: &Value, value: Option<&Value>) -> Option<Value> {
    let json = value.cloned().unwrap_or_default();
    let text = || match &json {
        Value::Null => String::new(),
        Value::String(text) => text.clone(),
        other => other.to_string(),
    };
    let list = || {
        if json.is_array() {
            json.clone()
        } else {
            Value::Array(Vec::new())
        }
    };
    let choice = || if json == "" { Value::Null } else { json.clone() };
    let multiple = field["multiple"] == true;
    Some(match field["component"].as_str() {
        Some("TextInput") if field["type"] == "number" => match &json {
            Value::Number(_) => json.clone(),
            Value::String(text) => number_value(text),
            _ => Value::Null,
        },
        Some("TextInput") if field["type"] == "password" => text_value(field, String::new()),
        Some("TextInput" | "Textarea" | "ColorPicker") => text_value(field, text()),
        Some("Select" | "ToggleButtons") if multiple => list(),
        Some("Select" | "Radio" | "ToggleButtons") => choice(),
        Some("Toggle" | "Checkbox") => Value::Bool(json == true),
        Some("DateTimePicker" | "TimePicker") => match &json {
            Value::String(text) if !text.is_empty() => json.clone(),
            _ => Value::Null,
        },
        Some("TagsInput" | "CheckboxList") => list(),
        Some("FileUpload") if multiple => list(),
        Some("FileUpload") => match &json {
            Value::String(text) if !text.is_empty() => json.clone(),
            _ => Value::Null,
        },
        Some("KeyValue") if json.is_object() => json,
        Some("KeyValue") => Value::Object(Map::new()),
        Some("Hidden") => value?.clone(),
        _ => json,
    })
}

/// A text's value: `null` for an empty text of a nullable column, so that clearing it stores no value.
fn text_value(field: &Value, text: String) -> Value {
    if field["nullable"] == true && text.is_empty() {
        Value::Null
    } else {
        Value::String(text)
    }
}

/// A number input's value from its text: a number, or `null` when it is empty. Text that isn't a
/// number, or an integer that a double can't hold exactly, stays as typed.
fn number_value(text: &str) -> Value {
    const MAX_SAFE_INTEGER: f64 = 9_007_199_254_740_991.0;
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return Value::Null;
    }
    match trimmed.parse::<f64>() {
        Ok(number) if number.is_finite() && number.fract() == 0.0 && number.abs() <= MAX_SAFE_INTEGER => {
            Value::from(number as i64)
        }
        Ok(number) if number.is_finite() && number.fract() != 0.0 => Value::from(number),
        _ => Value::String(text.to_owned()),
    }
}

/// A route key as the URL spells it.
fn key_string(value: &Value) -> Option<String> {
    match value {
        Value::String(key) => Some(key.clone()),
        Value::Number(key) => Some(key.to_string()),
        _ => None,
    }
}

/// The field `name` among `components`, or among the children of a layout component.
fn find_field<'a>(components: &'a Value, name: &str) -> Option<&'a Value> {
    components.as_array()?.iter().find_map(|component| {
        if component["name"] == name {
            Some(component)
        } else {
            find_field(&component["children"], name)
        }
    })
}

/// The names of a table's columns or filters.
fn component_names(components: &Value) -> Vec<&str> {
    components
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|component| component["name"].as_str())
        .collect()
}

fn field_names<'a>(components: &'a Value, names: &mut Vec<&'a str>) {
    for component in components.as_array().into_iter().flatten() {
        names.extend(component["name"].as_str());
        field_names(&component["children"], names);
    }
}

/// Whether `component` is an entry, which shows a value and writes nothing.
fn is_entry(component: &Value) -> bool {
    component["component"]
        .as_str()
        .is_some_and(|name| name.ends_with("Entry"))
}

/// The entry `name` among `components`, or among the children of a layout component, with the key
/// of the innermost lazy section around it, starting from `lazy`.
fn find_entry<'a>(components: &'a Value, name: &str, lazy: Option<&'a str>) -> Option<(&'a Value, Option<&'a str>)> {
    components.as_array()?.iter().find_map(|component| {
        if component["name"] == name && is_entry(component) {
            Some((component, lazy))
        } else {
            find_entry(&component["children"], name, component["lazy"].as_str().or(lazy))
        }
    })
}

fn entry_names<'a>(components: &'a Value, names: &mut Vec<&'a str>) {
    for component in components.as_array().into_iter().flatten() {
        if is_entry(component) {
            names.extend(component["name"].as_str());
        }
        entry_names(&component["children"], names);
    }
}

/// The actions of a list of action items, those of their groups included.
fn flatten_actions<'a>(items: &'a Value, actions: &mut Vec<&'a Value>) {
    for item in items.as_array().into_iter().flatten() {
        match item.get("group") {
            Some(group) => flatten_actions(group, actions),
            None => actions.push(item),
        }
    }
}

/// Reads a page's `props` as their type `P`, or says why they aren't.
fn read_props<P: DeserializeOwned>(props: Value) -> Result<(), String> {
    serde_json::from_value::<P>(props).map(drop).map_err(|error| {
        let name = type_name::<P>().rsplit("::").next().unwrap_or_default();
        format!("expected the page's props as `{name}` names them, but {error}")
    })
}

/// The names of the actions of a list of action items, those of their groups included.
fn action_names(items: &Value) -> Vec<&str> {
    let mut actions = Vec::new();
    flatten_actions(items, &mut actions);
    actions.iter().filter_map(|action| action["name"].as_str()).collect()
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn page(props: Value) -> AssertableHalogenPage {
        page_of("Halogen/Resources/Index", props)
    }

    fn resource(key: &str) -> Value {
        json!({
            "slug": "categories",
            "recordRouteKeyName": key,
            "form": { "components": [
                { "component": "TextInput", "name": "name" },
                { "component": "Section", "children": [{ "component": "TextInput", "name": "slug" }] },
            ] },
            "table": {
                "columns": [{ "component": "TextColumn", "name": "name" }],
                "filters": [{ "component": "TernaryFilter", "name": "verified" }],
            },
        })
    }

    #[test]
    fn table_records_are_found_by_their_route_key() {
        page(json!({ "resource": resource("slug"), "records": { "data": [{ "id": 1, "slug": "news" }, { "id": 2, "slug": "tips" }] } }))
            .component("Halogen/Resources/Index")
            .assert_can_see_table_records(["news", "tips"])
            .assert_can_not_see_table_records([1, 2]);
    }

    #[test]
    fn table_records_are_counted_by_the_total_or_else_on_the_page() {
        page(json!({ "resource": resource("id"), "records": { "data": [{ "id": 1 }], "total": 3 } }))
            .assert_count_table_records(3);
        page(json!({ "resource": resource("id"), "records": { "data": [{ "id": 1 }], "next_cursor": null } }))
            .assert_count_table_records(1);
    }

    #[test]
    fn filters_and_fields_are_found_by_name() {
        let page = page(json!({ "resource": resource("id") }));
        page.assert_form_field_exists("name")
            .assert_form_field_exists("slug")
            .assert_table_filter_exists("verified");
        assert_eq!(page.form_field("slug")["component"], "TextInput");
    }

    #[test]
    #[should_panic(expected = "expected the form to have the field `title`, but it has [\"name\", \"slug\"]")]
    fn a_missing_field_names_the_fields_there_are() {
        page(json!({ "resource": resource("id") })).assert_form_field_exists("title");
    }

    #[test]
    #[should_panic(expected = "expected the table to have the filter `published`, but it has [\"verified\"]")]
    fn a_missing_filter_names_the_filters_there_are() {
        page(json!({ "resource": resource("id") })).assert_table_filter_exists("published");
    }

    #[test]
    #[should_panic(expected = "expected the table to show the record `2`, but it shows [\"1\"]")]
    fn a_missing_record_names_the_records_there_are() {
        page(json!({ "resource": resource("id"), "records": { "data": [{ "id": 1 }] } }))
            .assert_can_see_table_records([1, 2]);
    }

    #[test]
    #[should_panic(expected = "expected the table to have 2 records, but it has 3")]
    fn a_wrong_count_names_the_total() {
        page(json!({ "resource": resource("id"), "records": { "data": [], "total": 3 } }))
            .assert_count_table_records(2);
    }

    #[test]
    #[should_panic(expected = "expected the Halogen page `Halogen/Resources/Edit`")]
    fn the_component_is_compared_without_a_page_file() {
        page(json!({})).component("Halogen/Resources/Edit");
    }

    fn page_of(component: &str, props: Value) -> AssertableHalogenPage {
        let body = json!({ "component": component, "props": props, "url": "/admin/posts", "version": "1" });
        AssertableHalogenPage::unchecked(AssertablePage::from_body(&body.to_string()), StatusCode::OK)
    }

    fn form(components: Value) -> Value {
        json!({ "slug": "posts", "recordRouteKeyName": "id", "form": { "components": components } })
    }

    fn post_form() -> Value {
        form(json!([
            { "component": "TextInput", "name": "title" },
            { "component": "Select", "name": "user_id", "hiddenOn": ["edit"] },
            { "component": "Section", "hiddenOn": ["create"], "children": [
                { "component": "TextInput", "name": "canonical_url", "disabled": true },
                { "component": "TextEntry", "name": "created_at" },
            ] },
            { "component": "Toggle", "name": "published", "default": false, "disabledOn": ["edit"] },
            { "component": "DateTimePicker", "name": "published_at", "visibleWhen": { "op": "isTrue", "field": "published" } },
            { "component": "Radio", "name": "audience", "default": "everyone" },
            { "component": "TextInput", "name": "team", "disabledWhen": { "op": "eq", "field": "audience", "value": "everyone" } },
            { "component": "Select", "name": "reviewer_id", "readOnly": true },
        ]))
    }

    #[test]
    fn fields_are_hidden_by_operation_and_by_conditions_over_the_defaults() {
        let create = page_of("Halogen/Resources/Create", json!({ "resource": post_form() }));
        create
            .assert_form_field_hidden("canonical_url")
            .assert_form_field_hidden("created_at")
            .assert_form_field_hidden("published_at")
            .assert_form_field_disabled("team")
            .assert_form_field_disabled("canonical_url")
            .assert_form_field_read_only("reviewer_id")
            .assert_form_field_does_not_exist("featured")
            .assert_form_field_visible("title")
            .assert_form_field_visible("user_id")
            .assert_form_field_visible("team")
            .assert_form_field_enabled("published")
            .assert_form_field_enabled("reviewer_id");
    }

    #[test]
    fn an_edit_page_starts_from_the_record() {
        let record = json!({ "id": 1, "published": true, "audience": "team", "canonical_url": "https://a.test" });
        let edit = page_of(
            "Halogen/Resources/Edit",
            json!({ "resource": post_form(), "record": record }),
        );
        edit.assert_form_field_hidden("user_id")
            .assert_form_field_disabled("published")
            .assert_form_field_disabled("canonical_url")
            .assert_form_field_visible("created_at")
            .assert_form_field_visible("canonical_url")
            .assert_form_field_enabled("team")
            // A disabled switch submits nothing, so the picker it shows is hidden.
            .assert_form_field_hidden("published_at");
    }

    #[test]
    fn values_start_as_the_browsers_form_store_gives_them() {
        let form = form(json!([
            { "component": "TextInput", "name": "title" },
            { "component": "TextInput", "name": "subtitle", "nullable": true },
            { "component": "TextInput", "name": "views", "type": "number" },
            { "component": "TagsInput", "name": "tags" },
            { "component": "TextInput", "name": "slug", "hiddenWhen": { "op": "eq", "field": "title", "value": "" } },
            { "component": "TextInput", "name": "lede", "hiddenWhen": { "op": "eq", "field": "subtitle", "value": "" } },
            { "component": "TextInput", "name": "rank", "visibleWhen": { "op": "eq", "field": "views", "value": 3 } },
            { "component": "TextInput", "name": "topic", "hiddenWhen": { "op": "filled", "field": "tags" } },
        ]));
        page_of("Halogen/Resources/Create", json!({ "resource": form }))
            .assert_form_field_hidden("slug")
            .assert_form_field_visible("lede")
            .assert_form_field_hidden("rank")
            .assert_form_field_visible("topic");
        let record = json!({ "id": 1, "title": "Hi", "subtitle": "", "views": "3", "tags": null });
        page_of("Halogen/Resources/Edit", json!({ "resource": form, "record": record }))
            .assert_form_field_visible("slug")
            .assert_form_field_visible("lede")
            .assert_form_field_visible("rank");
    }

    #[test]
    fn a_number_inputs_text_reads_as_the_browser_reads_it() {
        assert_eq!(number_value(" 42 "), json!(42));
        assert_eq!(number_value("1.5"), json!(1.5));
        assert_eq!(number_value(""), Value::Null);
        assert_eq!(number_value("abc"), json!("abc"));
        assert_eq!(number_value("9007199254740993"), json!("9007199254740993"));
    }

    #[test]
    #[should_panic(expected = "expected the form to hide the field `title` on the create page, but it shows it")]
    fn a_shown_field_is_not_hidden() {
        page_of("Halogen/Resources/Create", json!({ "resource": post_form() })).assert_form_field_hidden("title");
    }

    #[test]
    #[should_panic(expected = "expected the form to have the field `featured`")]
    fn a_hidden_field_must_be_in_the_form() {
        page_of("Halogen/Resources/Create", json!({ "resource": post_form() })).assert_form_field_hidden("featured");
    }

    /// The cases that every resolver of the conditions shares (`FieldStates::resolve` and `resolveFields`).
    #[test]
    fn conditions_settle_as_the_shared_cases_do() {
        #[derive(serde::Deserialize)]
        struct Case {
            name: String,
            fields: Vec<Value>,
            values: Map<String, Value>,
            excluded: Option<Vec<String>>,
            unsettled: Option<Vec<String>>,
        }
        #[derive(serde::Deserialize)]
        struct Fixture {
            cases: Vec<Case>,
        }
        let fixture: Fixture =
            serde_json::from_str(include_str!("../../../halogen-schema/fixtures/field-state-cases.json")).unwrap();
        for case in fixture.cases {
            let components = Value::Array(case.fields);
            let form = FormState::new(&components, Operation::Create, Some(&case.values));
            let names = |filter: &dyn Fn(&str) -> bool| -> Vec<String> {
                form.fields
                    .iter()
                    .filter_map(|field| field["name"].as_str())
                    .filter(|name| filter(name))
                    .map(str::to_owned)
                    .collect()
            };
            match case.unsettled {
                Some(unsettled) => assert_eq!(names(&|name| form.unsettled.contains(name)), unsettled, "{}", case.name),
                None => {
                    assert!(form.unsettled.is_empty(), "{}", case.name);
                    let excluded = names(&|name| form.is_hidden(name) || form.is_disabled(name));
                    assert_eq!(Some(excluded), case.excluded, "{}", case.name);
                }
            }
        }
    }

    #[test]
    fn no_form_errors_are_read_from_the_errors_prop() {
        page(json!({ "errors": {} })).assert_has_no_form_errors();
    }

    #[test]
    #[should_panic(expected = "expected the form to have no errors, but it has errors on [\"title\"]")]
    fn an_error_fails_the_assertion_of_none() {
        page(json!({ "errors": { "title": "Required." } })).assert_has_no_form_errors();
    }

    #[test]
    fn record_abilities_come_from_the_list() {
        page(json!({ "can": { "1": ["view", "update"], "2": [] } }))
            .assert_record_allowed(RecordAbility::Update, 1)
            .assert_record_forbidden(RecordAbility::Delete, 1)
            .assert_record_forbidden(RecordAbility::View, 2);
    }

    #[test]
    #[should_panic(
        expected = "expected the user to be forbidden to update the record `1`, but they may [\"view\", \"update\"]"
    )]
    fn an_allowed_ability_is_not_forbidden() {
        page(json!({ "can": { "1": ["view", "update"] } })).assert_record_forbidden(RecordAbility::Update, 1);
    }

    struct Publish;

    impl ActionName for Publish {
        const NAME: &'static str = "publish";
    }

    struct Archive;

    impl ActionName for Archive {
        const NAME: &'static str = "archive";
    }

    #[test]
    fn record_actions_are_found_on_the_list_and_on_the_record_page() {
        page(json!({ "recordActions": { "1": { "publish": { "disabled": true } }, "2": {} } }))
            .assert_record_action_visible::<Publish>(1)
            .assert_record_action_hidden::<Archive>(1)
            .assert_record_action_hidden::<Publish>(2);
        page_of(
            "Halogen/Resources/Edit",
            json!({ "resource": form(json!([])), "record": { "id": 1 }, "actionStates": { "archive": {} } }),
        )
        .assert_record_action_visible::<Archive>(1)
        .assert_record_action_hidden::<Publish>(1);
    }

    #[test]
    #[should_panic(expected = "expected the page of the record `2`, but it's of `1`")]
    fn a_record_page_shows_the_actions_of_its_record_only() {
        page_of(
            "Halogen/Resources/Edit",
            json!({ "resource": form(json!([])), "record": { "id": 1 }, "actionStates": {} }),
        )
        .assert_record_action_hidden::<Publish>(2);
    }

    #[test]
    #[should_panic(expected = "expected the record `1` to show the action `archive`, but it shows [\"publish\"]")]
    fn a_hidden_action_names_the_shown_ones() {
        page(json!({ "recordActions": { "1": { "publish": {} } } })).assert_record_action_visible::<Archive>(1);
    }

    #[test]
    fn a_failure_tells_the_status_message_component_and_url_first_without_the_shared_props() {
        let body = json!({
            "component": "Halogen/Error",
            "props": {
                "error": { "status": 403, "message": "Only editors change the settings." },
                "translations": { "actions.delete": "Delete" },
                "panel": { "path": "/admin" },
                "head": ["<title>Forbidden</title>"],
                "auth": { "user": null },
            },
            "url": "/admin/settings",
            "version": "1",
        });
        let page =
            AssertableHalogenPage::unchecked(AssertablePage::from_body(&body.to_string()), StatusCode::FORBIDDEN);
        let failure = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            page.component("Halogen/Pages/Show");
        }))
        .expect_err("the component differs");
        let message = failure.downcast_ref::<String>().expect("a formatted message");
        let mut lines = message.lines();
        assert_eq!(lines.next(), Some("403 Forbidden: Only editors change the settings."));
        assert_eq!(lines.next(), Some("`Halogen/Error` at /admin/settings"));
        assert_eq!(
            lines.nth(1),
            Some("expected the Halogen page `Halogen/Pages/Show`, but it's `Halogen/Error`")
        );
        assert!(message.contains("\"auth\""), "{message}");
        for shared in ["actions.delete", "/admin\"", "<title>"] {
            assert!(!message.contains(shared), "{message}");
        }
    }

    fn read(component: &str, props: Value) -> AssertableHalogenPage {
        let body = json!({ "component": component, "props": props, "url": "/admin", "version": "1" });
        AssertableHalogenPage::new(AssertablePage::from_body(&body.to_string()), StatusCode::OK)
    }

    #[test]
    fn a_page_reads_as_its_props_type_beside_the_frameworks_props() {
        read(
            "Halogen/Auth/Login",
            json!({ "url": "/admin/login", "auth": { "user": null }, "errors": {}, "head": ["<title>Log in</title>"] }),
        );
        read(
            "Halogen/Resources/Index",
            json!({ "widget:posts-overview": { "total": 3 } }),
        );
        read("Reports/Show", json!({ "anything": true }));
    }

    #[test]
    #[should_panic(
        expected = "expected the page's props as `AuthLoginProps` names them, but unknown field `requestPasswordResetUri`"
    )]
    fn a_renamed_prop_fails_the_page() {
        read(
            "Halogen/Auth/Login",
            json!({ "requestPasswordResetUri": "/admin/forgot-password" }),
        );
    }

    #[test]
    #[should_panic(
        expected = "expected the page's props as `ResourcesIndexProps` names them, but unknown field `relationManager:posts`"
    )]
    fn a_prop_that_the_page_has_not_fails_it() {
        read("Halogen/Resources/Index", json!({ "relationManager:posts": {} }));
    }

    #[test]
    #[should_panic(expected = "expected the page's props as `ResourcesEditProps` names them, but invalid type")]
    fn a_prop_of_another_type_fails_the_page() {
        read("Halogen/Resources/Edit", json!({ "canView": "yes" }));
    }

    #[test]
    fn a_toast_is_asserted_by_its_status_and_title_among_the_others_or_its_absence() {
        let body = |flash: Value| json!({ "component": "Halogen/Resources/Index", "props": {}, "url": "/admin/posts", "version": "1", "flash": flash });
        let page = |flash| {
            AssertableHalogenPage::unchecked(AssertablePage::from_body(&body(flash).to_string()), StatusCode::OK)
        };
        page(json!({ "toasts": [{ "title": "Sent.", "status": "info" }, { "title": "Saved.", "status": "success" }] }))
            .assert_notified(Status::Info, "Sent.")
            .assert_notified(Status::Success, "Saved.");
        page(json!({ "toasts": [{ "title": "Gone.", "status": "danger" }] })).assert_action_halted();
        page(json!({})).assert_not_notified();
    }

    #[test]
    #[should_panic(expected = "expected the action to halt with a danger toast, but the page shows")]
    fn a_success_is_not_a_halt() {
        let body = json!({
            "component": "Halogen/Resources/Index", "props": {}, "url": "/admin/posts", "version": "1",
            "flash": { "toasts": [{ "title": "Saved.", "status": "success" }] },
        });
        AssertableHalogenPage::unchecked(AssertablePage::from_body(&body.to_string()), StatusCode::OK)
            .assert_action_halted();
    }

    #[test]
    fn a_record_action_is_disabled_with_its_tooltip() {
        page(json!({ "recordActions": { "1": { "publish": { "disabled": true, "tooltip": "Not yours." }, "archive": {} } } }))
            .assert_record_action_disabled::<Publish>(1, Some("Not yours."))
            .assert_record_action_enabled::<Archive>(1);
    }

    #[test]
    #[should_panic(
        expected = "expected the action `publish` of the record `1` to have the tooltip None, but it has Some(\"Not yours.\")"
    )]
    fn a_disabled_actions_tooltip_is_compared() {
        page(json!({ "recordActions": { "1": { "publish": { "disabled": true, "tooltip": "Not yours." } } } }))
            .assert_record_action_disabled::<Publish>(1, None);
    }

    #[test]
    fn actions_are_found_in_groups_with_their_label_and_color() {
        let toolbar = json!([{ "group": [{ "name": "publish", "label": "Publish", "color": "success" }] }]);
        page(json!({
            "resource": { "table": { "toolbarActions": toolbar } },
            "bulkActions": { "1": ["publish"], "2": [] },
        }))
        .assert_bulk_action_visible::<Publish>()
        .assert_bulk_action_hidden::<Archive>()
        .assert_action_has_label::<Publish>("Publish")
        .assert_action_has_color::<Publish>(Color::Success);
        page(json!({ "resource": { "table": { "toolbarActions": toolbar } }, "bulkActions": {} }))
            .assert_bulk_action_hidden::<Publish>();
    }

    #[test]
    fn header_and_page_actions_are_shown_by_their_states() {
        page_of(
            "Halogen/Resources/Edit",
            json!({ "headerActions": [{ "name": "publish" }, { "name": "archive" }], "actionStates": { "publish": {} } }),
        )
        .assert_header_action_visible::<Publish>()
        .assert_header_action_hidden::<Archive>();
        page_of(
            "Halogen/Pages/Show",
            json!({ "page": { "headerActions": [{ "name": "archive" }] } }),
        )
        .assert_page_action_visible::<Archive>()
        .assert_page_action_hidden::<Publish>();
    }

    #[test]
    fn entries_are_found_in_the_view_pages_infolist_with_their_states() {
        let infolist = json!({ "components": [
            { "component": "TextEntry", "name": "title" },
            { "component": "TextEntry", "name": "created_at", "hiddenOn": ["view"] },
            { "component": "Section", "lazy": "activity", "children": [{ "component": "TextEntry", "name": "word_count" }] },
        ] });
        let view = page_of(
            "Halogen/Resources/View",
            json!({
                "resource": { "infolist": infolist, "form": { "components": [] } },
                "record": { "title": "Hello" },
            }),
        );
        view.assert_infolist_entry_exists("word_count")
            .assert_infolist_entry_hidden("created_at")
            .assert_infolist_entry_state("title", "Hello");
    }

    #[test]
    #[should_panic(
        expected = "whose lazy section loads once it shows: assert on `lazyEntries.activity.values.word_count` of `reload_only(&[\"lazyEntries.activity\"])`"
    )]
    fn a_lazy_entrys_state_waits_for_its_section() {
        let infolist = json!({ "components": [
            { "component": "Section", "lazy": "activity", "children": [{ "component": "TextEntry", "name": "word_count" }] },
        ] });
        page_of(
            "Halogen/Resources/View",
            json!({ "resource": { "infolist": infolist }, "record": {} }),
        )
        .assert_infolist_entry_state("word_count", 3);
    }

    #[test]
    #[should_panic(expected = "expected the page to have the entry `views`, but it has [\"title\"]")]
    fn a_missing_entry_names_the_entries_there_are() {
        let form = json!({ "components": [
            { "component": "TextInput", "name": "slug" },
            { "component": "TextEntry", "name": "title" },
        ] });
        page_of("Halogen/Resources/Edit", json!({ "resource": { "form": form } }))
            .assert_infolist_entry_exists("views");
    }
}
