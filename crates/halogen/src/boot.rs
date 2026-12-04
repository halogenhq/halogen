//! The checks a panel passes before it serves a request. As the panel's builder adds each resource,
//! page, dashboard and item, it notes what is wrong with it rather than panicking, and the panel's
//! boot then fails once, with a report of every problem: slugs that two resources or pages share or
//! that the panel's own routes take, empty labels, relationships whose related model has no
//! resource, and what each resource's `new` found, such as a field it can't save or a cursor sort by
//! a nullable column. [`assert_panel_boots`](crate::testing::assert_panel_boots) runs the same
//! checks in a test.

use std::fmt;

use laravel::auth::Authenticatable;
use serde::Serialize;
use serde_json::{Map, Value};

use crate::Panel;
use crate::custom::CustomPage;
use crate::dashboard::{AnyDashboard, Dashboard, RegisteredDashboard};
use crate::page::{Page, Registered};
use crate::resource::Resource;
use crate::schema::{self, ActionItem};

/// The panel's own paths, which a resource's or a page's routes would collide with.
const RESERVED_SLUGS: [&str; 8] = [
    "login",
    "logout",
    "uploads",
    "forgot-password",
    "reset-password",
    "verify-email",
    "password",
    "database-notifications",
];

/// What the panel's builder found as it added each resource, page, dashboard and item.
#[derive(Debug, Clone, Default)]
pub(crate) struct BootChecks {
    /// The type that takes each slug, as `("PostResource", "posts")`, in the order they were added.
    slugs: Vec<(String, String)>,
    /// The problems of what was added, each naming what it is in.
    problems: Vec<String>,
}

impl BootChecks {
    /// Notes the resource that the type `name` builds: its slug, what its `new` found, and its empty
    /// labels and action modals' relationship selects that its form has none like.
    pub(crate) fn resource<U>(&mut self, name: &str, resource: &dyn Resource<U>) {
        self.slugs.push((name.to_owned(), resource.slug().to_owned()));
        self.problems.extend_from_slice(resource.problems());
        let schema = resource.schema();
        self.unlabeled(name, &unlabeled(&schema), "Title");
        let unrelated = crate::action::unrelated_selects(&schema);
        if !unrelated.is_empty() {
            self.problems.push(format!(
                "{name}'s form has no relationship select of the same column and title as {}: an action's \
                 relationship select chooses among the records that the form's does",
                unrelated.join(", "),
            ));
        }
    }

    /// Notes the schema page `P`: its slug, its empty labels, and what its form needs that a page hasn't.
    pub(crate) fn page<P: Page>(&mut self, page: &Registered<P>) {
        let name = short_name::<P>();
        self.slugs.push((name.to_owned(), P::SLUG.to_owned()));
        let schema = page.schema();
        let mut unlabeled = Vec::new();
        if is_blank(&schema.title) {
            unlabeled.push("its title".to_owned());
        }
        for component in &schema.form.components {
            unlabeled_fields(&component.component, &component.props, "the form", &mut unlabeled);
        }
        unlabeled_actions(&schema.header_actions, &mut unlabeled);
        self.unlabeled(name, &unlabeled, "Title");
        self.problems.extend(page.problems(name));
    }

    /// Notes the custom page `P`: its slug, its title, and its component's name.
    pub(crate) fn custom_page<P: CustomPage>(&mut self) {
        let name = short_name::<P>();
        self.slugs.push((name.to_owned(), P::SLUG.to_owned()));
        if is_blank(P::TITLE) {
            self.problems
                .push(format!("{name} has an empty title: give it a `TITLE`"));
        }
        if is_blank(P::COMPONENT) {
            self.problems.push(format!(
                "{name}'s `COMPONENT` is empty: give it the name that the asset module registers"
            ));
        } else if P::COMPONENT.starts_with("Halogen/") {
            self.problems.push(format!(
                "{name}'s component `{}` is in Halogen's own `Halogen/` namespace: give it a name of its own",
                P::COMPONENT,
            ));
        }
    }

    /// Notes the dashboard `D`: its filters' empty labels and what they need that a dashboard hasn't.
    pub(crate) fn dashboard<D: Dashboard>(&mut self, dashboard: &RegisteredDashboard<D>) {
        let name = short_name::<D>();
        let mut unlabeled = Vec::new();
        for component in dashboard.schema().filters.iter().flat_map(|form| &form.components) {
            unlabeled_fields(&component.component, &component.props, "the filters", &mut unlabeled);
        }
        self.unlabeled(name, &unlabeled, "From");
        self.problems.extend(dashboard.problems(name));
    }

    /// Notes a problem of the panel's own configuration.
    pub(crate) fn problem(&mut self, problem: String) {
        self.problems.push(problem);
    }

    fn unlabeled(&mut self, name: &str, unlabeled: &[String], example: &str) {
        if !unlabeled.is_empty() {
            self.problems.push(format!(
                "{name} has an empty label on {}: give each a label, as in `.label(\"{example}\")`",
                unlabeled.join(", "),
            ));
        }
    }

    /// The slugs that the panel's own paths take, and those that two resources or pages share.
    fn slug_problems(&self) -> Vec<String> {
        let mut problems = Vec::new();
        for (index, (_, slug)) in self.slugs.iter().enumerate() {
            if self.slugs[..index].iter().any(|(_, other)| other == slug) {
                continue;
            }
            let owners: Vec<&str> = self
                .slugs
                .iter()
                .filter(|(_, other)| other == slug)
                .map(|(owner, _)| owner.as_str())
                .collect();
            if RESERVED_SLUGS.contains(&slug.as_str()) {
                problems.push(format!(
                    "{}'s slug `{slug}` is one of the panel's own paths, whose routes would shadow it: give it another",
                    and_list(&owners),
                ));
            } else if owners.len() > 1 {
                problems.push(format!(
                    "{} share the slug `{slug}`, so only the first would be reachable: give each its own",
                    and_list(&owners),
                ));
            }
        }
        problems
    }
}

/// Every problem that keeps a panel from booting, which its boot reports at once.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct BootError {
    path: &'static str,
    problems: Vec<String>,
}

impl fmt::Display for BootError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "the panel at `{}` can't boot:", self.path)?;
        for problem in &self.problems {
            write!(f, "\n- {problem}")?;
        }
        Ok(())
    }
}

impl<U: Authenticatable + Serialize> Panel<U> {
    /// Checks that the panel can boot: what its builder noted, its slugs, the related models of its
    /// resources' relationships and relation managers, which need resources of their own to scope and
    /// authorize the records they offer and write, and its locale's messages.
    pub(crate) fn check(&self) -> Result<(), BootError> {
        let mut problems = self.checks.problems.clone();
        problems.extend(self.checks.slug_problems());
        for resource in &self.resources {
            for (field, model) in resource.relationships() {
                if self.resource_of(model).is_none() {
                    problems.push(format!(
                        "the `{}` resource's `{field}` relates to a model that the panel has no resource for: add \
                         that model's resource, whose query scope and policy bound the records it offers and writes",
                        resource.slug(),
                    ));
                }
            }
            for manager in resource.relation_managers() {
                let manager = manager.manager();
                problems.extend_from_slice(manager.problems());
                if self.resource_of(manager.related_model()).is_none() {
                    problems.push(format!(
                        "the `{}` resource's relation manager of `{}` manages records of a model that the panel has \
                         no resource for: add that model's resource, whose query scope and policy the manager's \
                         records keep to",
                        resource.slug(),
                        manager.relationship(),
                    ));
                }
            }
        }
        if let Err(problem) = self.translator.panel_locale(self.locale) {
            problems.push(problem);
        }
        match problems.is_empty() {
            true => Ok(()),
            false => Err(BootError {
                path: self.path,
                problems,
            }),
        }
    }
}

/// The name of the type `T` without its path, such as `PostResource`.
pub(crate) fn short_name<T: ?Sized>() -> &'static str {
    std::any::type_name::<T>().rsplit("::").next().unwrap_or_default()
}

/// `A`, `A and B`, or `A, B and C`.
fn and_list(items: &[&str]) -> String {
    match items {
        [] => String::new(),
        [one] => (*one).to_owned(),
        [init @ .., last] => format!("{} and {last}", init.join(", ")),
    }
}

/// What has an empty label in a resource's schema, such as "the form's `title` (TextInput)".
fn unlabeled(schema: &schema::Resource) -> Vec<String> {
    let mut unlabeled = Vec::new();
    if is_blank(&schema.navigation_label) {
        unlabeled.push("its navigation label".to_owned());
    }
    for component in &schema.form.components {
        unlabeled_fields(&component.component, &component.props, "the form", &mut unlabeled);
    }
    let table = &schema.table;
    for column in table.columns.iter().filter(|column| is_blank(&column.label)) {
        unlabeled.push(format!("the column `{}`", column.name));
    }
    for filter in table.filters.iter().filter(|filter| is_blank(&filter.label)) {
        unlabeled.push(format!("the filter `{}`", filter.name));
    }
    for items in [&table.record_actions, &table.toolbar_actions, &table.header_actions] {
        unlabeled_actions(items, &mut unlabeled);
    }
    unlabeled
}

/// Adds the actions of `items` with an empty label to `unlabeled`, and the fields of their modals.
fn unlabeled_actions(items: &[ActionItem], unlabeled: &mut Vec<String>) {
    let actions = items.iter().flat_map(|item| match item {
        ActionItem::Action(action) => std::slice::from_ref(&**action),
        ActionItem::Group(group) => &group.group[..],
    });
    for action in actions {
        let owner = format!("the action `{}`", action.name);
        for component in action.schema.iter().flatten() {
            unlabeled_fields(
                &component.component,
                &component.props,
                &format!("{owner}'s modal"),
                unlabeled,
            );
        }
        if is_blank(&action.label) {
            unlabeled.push(owner);
        }
    }
}

/// Adds a form component to `unlabeled` when it is a field or entry with an empty label, and its
/// children when it is a layout. A `Hidden` field shows nothing, so it needs no label.
fn unlabeled_fields(component: &str, props: &Map<String, Value>, owner: &str, unlabeled: &mut Vec<String>) {
    if let (Some(Value::String(name)), Some(Value::String(label))) = (props.get("name"), props.get("label"))
        && component != "Hidden"
        && is_blank(label)
    {
        unlabeled.push(format!("{owner}'s `{name}` ({component})"));
    }
    for child in props.get("children").and_then(Value::as_array).into_iter().flatten() {
        if let (Some(Value::String(component)), Some(props)) = (child.get("component"), child.as_object()) {
            unlabeled_fields(component, props, owner, unlabeled);
        }
    }
}

fn is_blank(label: &str) -> bool {
    label.trim().is_empty()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::entries::TextEntry;
    use crate::form::{Form, Hidden, Section, TextInput};
    use crate::model_column::fixtures::Post;
    use crate::schema::{Action, ActionGroup, Component};
    use crate::table::{Table, TernaryFilter, TextColumn};

    fn resource(form: Form<Post>, table: Table<Post>) -> schema::Resource {
        schema::Resource {
            navigation_label: "Posts".into(),
            form: form.to_schema(),
            table: table.to_schema(),
            ..schema::Resource::default()
        }
    }

    fn action(name: &str, label: &str) -> Action {
        Action {
            name: name.into(),
            label: label.into(),
            ..Action::default()
        }
    }

    #[test]
    fn labels_default_to_the_column_names() {
        let form = Form::<Post>::new().components((
            TextInput::new(Post::TITLE),
            Section::new("Details").schema((TextEntry::new(Post::CREATED_AT),)),
        ));
        let table = Table::<Post>::new()
            .columns((TextColumn::new(Post::TITLE),))
            .filters((TernaryFilter::new(Post::PUBLISHED),));
        assert!(unlabeled(&resource(form, table)).is_empty());
    }

    #[test]
    fn empty_labels_are_named_wherever_they_are() {
        let form = Form::<Post>::new().components((
            TextInput::new(Post::TITLE).label(""),
            Hidden::new(Post::VIEWS).label(""),
            Section::new("Details").schema((TextEntry::new(Post::CREATED_AT).label("  "),)),
        ));
        let table = Table::<Post>::new()
            .columns((TextColumn::new(Post::TITLE).label(""),))
            .filters((TernaryFilter::new(Post::PUBLISHED).label(""),));
        let mut schema = resource(form, table);
        schema.navigation_label = String::new();
        let input = Component {
            component: "TextInput".into(),
            props: [("name".into(), "reason".into()), ("label".into(), "".into())]
                .into_iter()
                .collect(),
        };
        schema.table.record_actions = vec![
            Action {
                schema: Some(vec![input]),
                ..action("publish", "Publish")
            }
            .into(),
            ActionItem::Group(ActionGroup {
                group: vec![action("archive", "")],
                ..ActionGroup::default()
            }),
        ];

        assert_eq!(
            unlabeled(&schema),
            [
                "its navigation label",
                "the form's `title` (TextInput)",
                "the form's `created_at` (TextEntry)",
                "the column `title`",
                "the filter `published`",
                "the action `publish`'s modal's `reason` (TextInput)",
                "the action `archive`",
            ]
        );
    }

    fn slugs(slugs: &[(&str, &str)]) -> BootChecks {
        BootChecks {
            slugs: slugs
                .iter()
                .map(|(owner, slug)| ((*owner).to_owned(), (*slug).to_owned()))
                .collect(),
            problems: Vec::new(),
        }
    }

    #[test]
    fn a_shared_slug_is_one_problem_that_names_every_owner() {
        let checks = slugs(&[
            ("PostResource", "posts"),
            ("TagResource", "tags"),
            ("ArticleResource", "posts"),
            ("PostsPage", "posts"),
        ]);
        assert_eq!(
            checks.slug_problems(),
            [
                "PostResource, ArticleResource and PostsPage share the slug `posts`, so only the first would be \
              reachable: give each its own"
            ]
        );
    }

    #[test]
    fn a_slug_of_the_panels_own_paths_is_a_problem() {
        let checks = slugs(&[("LoginResource", "login"), ("TagResource", "tags")]);
        assert_eq!(
            checks.slug_problems(),
            [
                "LoginResource's slug `login` is one of the panel's own paths, whose routes would shadow it: give it \
              another"
            ]
        );
    }

    #[test]
    fn the_report_lists_every_problem_under_the_panels_path() {
        let error = BootError {
            path: "/admin",
            problems: vec!["one".into(), "two".into()],
        };
        assert_eq!(error.to_string(), "the panel at `/admin` can't boot:\n- one\n- two");
    }
}
