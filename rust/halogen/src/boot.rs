// The builder notes a problem rather than panicking, so that the boot reports every one at once.

use std::borrow::Cow;
use std::fmt;

use laravel::config::Config;
use serde::Serialize;
use serde_json::{Map, Value};

use crate::PanelUser;
use crate::cluster::ClusterInfo;
use crate::custom::{CustomPage, RegisteredPage};
use crate::dashboard::{Dashboard, RegisteredDashboard};
use crate::http::routes::PANEL_SEGMENTS;
use crate::page::{AnyPage, Page, Registered};
use crate::panel;
use crate::plugin::{AssetModule, Target};
use crate::renderer::PanelRenderer;
use crate::resource::{Resource, TableAnswer};
use crate::schema::{self, ActionItem};
use crate::site::{place, within};
use crate::widgets::WidgetConfiguration;

#[derive(Debug, Clone, Default)]
pub(crate) struct BootChecks {
    slugs: Vec<(String, String)>,
    pub(crate) problems: Vec<String>,
    plugins: Vec<(&'static str, &'static str)>,
    plugin: Option<PluginScope>,
    pub(crate) renders: Vec<(String, String, bool)>,
    props: Vec<(String, String, Value)>,
    settings: Vec<(&'static str, Option<&'static str>)>,
    pub(crate) colors: Vec<(String, String)>,
    pub(crate) live_channels: Vec<(String, &'static str)>,
    // The slugs of the resources that the plugins add.
    pub(crate) plugin_resources: Vec<String>,
}

#[derive(Debug, Clone)]
struct PluginScope {
    id: &'static str,
    schema: u32,
    problems: usize,
    renders: Vec<(String, String, bool)>,
    modules: Vec<PluginModule>,
}

#[derive(Debug, Clone)]
struct PluginModule {
    name: String,
    target: Target,
    components: Vec<&'static str>,
    pages: Vec<&'static str>,
    schema: Option<u32>,
}

impl BootChecks {
    pub(crate) fn resource<U: 'static>(&mut self, name: &str, resource: &dyn Resource<U>) {
        self.slugs
            .push((self.owner(name), resource.identity().slug().to_owned()));
        if self.plugin.is_some() {
            self.plugin_resources.push(resource.identity().slug().to_owned());
        }
        let reported = self.problems.len();
        self.problems.extend_from_slice(resource.schema().problems());
        let schema = resource.schema().declared();
        self.custom_components(name, &schema);
        self.custom_widgets(name, resource.schema().header_widgets());
        self.custom_widgets(name, resource.schema().footer_widgets());
        self.problems.extend(crate::widgets::placement_problems(
            name,
            resource.schema().header_widgets(),
            resource.schema().footer_widgets(),
        ));
        self.problems.extend(crate::widgets::hidden_by_default_problems(
            name,
            resource
                .schema()
                .header_widgets()
                .iter()
                .chain(resource.schema().footer_widgets()),
            "a dashboard",
        ));
        self.unlabeled(name, &unlabeled(&schema), "Title");
        self.problems.extend(crate::action::key_binding::resource_problems(
            name,
            &schema.table,
            &resource.schema().page_headers(),
            resource.navigation().has_record_navigation(),
        ));
        self.list(name, resource, &schema.table);
        for lens in resource.navigation().lenses() {
            let owner = lens.owner(name);
            if schema.table.tabs.iter().any(|tab| tab.name == lens.name()) {
                self.problems.push(format!(
                    "{owner} has the name of one of the list's tabs, and a client reads both by name: give it another"
                ));
            }
            if let Some(shown) = resource.lens(lens.name()) {
                self.lens(&owner, &*shown);
            }
        }
        self.problems.extend(crate::action::form_action::problems::<U>(
            &format!("{name}'s form"),
            &resource.schema().form_actions(),
        ));
        place(&mut self.problems[reported..], resource.schema().site());
    }

    // Its actions and its form are the resource's, which checks them.
    fn lens<U: 'static>(&mut self, name: &str, lens: &dyn Resource<U>) {
        let table = lens.schema().declared().table;
        let own = schema::Table {
            record_actions: Vec::new(),
            toolbar_actions: Vec::new(),
            header_actions: Vec::new(),
            ..table.clone()
        };
        self.custom_components(name, &own);
        self.unlabeled(name, &unlabeled_table(&own), "Title");
        self.list(name, lens, &table);
    }

    fn list<U: 'static>(&mut self, name: &str, resource: &dyn Resource<U>, table: &schema::Table) {
        for event in resource.schema().live_events() {
            self.live_channels.push((self.owner(name), event.channel()));
        }
        self.problems.extend(crate::table::action_problems(
            name,
            table,
            &resource.schema().page_headers(),
        ));
        // The table for nobody in particular has the filters that one user can't see.
        let every_filter = resource.schema().table_schema_for(&TableAnswer::default());
        self.problems
            .extend(crate::table::filters_form_problems(name, &every_filter));
        self.problems.extend(crate::table::columns::editable_problems(
            name,
            table,
            &resource.schema().form_fields(),
        ));
    }

    pub(crate) fn cluster(&mut self, cluster: &ClusterInfo) {
        self.slugs.push((self.owner(cluster.name()), cluster.slug.to_owned()));
    }

    pub(crate) fn page<P: Page>(&mut self, page: &Registered<P>) {
        let name = short_name::<P>();
        self.slugs.push((self.owner(name), AnyPage::slug(page).to_owned()));
        let schema = page.schema();
        self.custom_components(name, &schema);
        let mut unlabeled = Vec::new();
        if is_blank(&schema.title) {
            unlabeled.push("its title".to_owned());
        }
        for component in &schema.form.components {
            unlabeled_fields(&component.component, &component.props, "the form", &mut unlabeled);
        }
        unlabeled_actions(&schema.header_actions, &mut unlabeled);
        self.unlabeled(name, &unlabeled, "Title");
        self.problems.extend(crate::action::key_binding::page_problems(
            name,
            [&schema.header_actions[..]],
        ));
        self.problems.extend(page.problems(name));
    }

    pub(crate) fn custom_page<P: CustomPage>(&mut self, page: &RegisteredPage<P>) {
        let name = short_name::<P>();
        self.slugs.push((self.owner(name), AnyPage::slug(page).to_owned()));
        self.renders(name.to_owned(), P::COMPONENT.to_owned(), true);
        if is_blank(&P::title().text()) {
            self.problems
                .push(format!("{name} has an empty title: give it a `title`"));
        }
        let actions = page.header_actions_schema();
        let mut unlabeled = Vec::new();
        unlabeled_actions(&actions, &mut unlabeled);
        self.unlabeled(name, &unlabeled, "Title");
        self.problems
            .extend(crate::action::key_binding::page_problems(name, [&actions[..]]));
        self.problems.extend(page.problems(name));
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

    pub(crate) fn dashboard<D: Dashboard>(&mut self, dashboard: &RegisteredDashboard<D>) {
        let name = short_name::<D>();
        let owner = self.owner(name);
        if RegisteredDashboard::<D>::is_home() {
            self.slugs
                .extend(["", "actions", "fields"].map(|slug| (owner.clone(), slug.to_owned())));
        } else {
            self.slugs.push((owner, AnyPage::slug(dashboard).to_owned()));
        }
        self.custom_widgets(name, dashboard.widgets());
        let schema = dashboard.schema();
        self.custom_colors(name, &serde_json::to_value(&schema).unwrap_or_default());
        let mut unlabeled = Vec::new();
        for component in schema.filters.iter().flat_map(|form| &form.components) {
            unlabeled_fields(&component.component, &component.props, "the filters", &mut unlabeled);
        }
        unlabeled_actions(&schema.header_actions, &mut unlabeled);
        self.unlabeled(name, &unlabeled, "From");
        self.problems.extend(crate::action::key_binding::page_problems(
            name,
            [&schema.header_actions[..]],
        ));
        self.problems.extend(dashboard.problems(name));
    }

    pub(crate) fn panel_widget<U>(&mut self, widget: &WidgetConfiguration<U>) {
        if let Some(component) = widget.custom_component() {
            let owner = match self.plugin {
                Some(_) => format!("widget `{}`", widget.name()),
                None => format!("the panel's widget `{}`", widget.name()),
            };
            self.renders(owner, component.to_owned(), false);
        }
        if !widget.pages().is_empty() {
            self.problems.push(format!(
                "its widget `{}` is placed on a resource's page with `on`, but the home dashboard shows each of the \
                 panel's widgets: drop the `on`",
                widget.name(),
            ));
        }
    }

    pub(crate) fn problem(&mut self, problem: String) {
        self.problems.push(problem);
    }

    // Plugins register after the host's builder, so a plugin's value would replace the host's.
    pub(crate) fn sets(&mut self, setting: &'static str) {
        let plugin = self.plugin.as_ref().map(|plugin| plugin.id);
        let Some((_, first)) = self.settings.iter().find(|(other, _)| *other == setting) else {
            self.settings.push((setting, plugin));
            return;
        };
        if plugin.is_none() || *first == plugin {
            return;
        }
        let problem = match first {
            None => format!(
                "it sets `{setting}`, which the panel sets as well: keep one, by dropping the panel's or by \
                 configuring the plugin without its own"
            ),
            Some(other) => format!(
                "it sets `{setting}`, which the `{other}` plugin sets as well: keep one, by configuring one plugin \
                 without its own"
            ),
        };
        self.problems.push(problem);
    }

    // A setting of the host's that no plugin's conflicts with.
    pub(crate) fn sets_beside(&mut self, setting: &'static str) {
        if self.plugin.is_none() && !self.is_set_by_host(setting) {
            self.settings.push((setting, None));
        }
    }

    pub(crate) fn is_set_by_host(&self, setting: &str) -> bool {
        self.settings
            .iter()
            .any(|(other, plugin)| *other == setting && plugin.is_none())
    }

    pub(crate) fn plugin_id(&self) -> Option<&'static str> {
        self.plugin.as_ref().map(|plugin| plugin.id)
    }

    // A security setting that a plugin turned off would weaken every host that installs it, set or not.
    pub(crate) fn host_only(&mut self, setting: &'static str) {
        if self.plugin.is_some() {
            self.problems.push(format!(
                "it sets `{setting}`, which only the host may set, since it weakens the panel's security: drop it \
                 from the plugin, and let its docs ask the host to call `{setting}()` where the host wants it"
            ));
        }
    }

    pub(crate) fn component(&mut self, owner: String, component: &str, props: Option<&Value>) {
        if let Some(props) = props {
            self.props
                .push((self.owner(&owner), component.to_owned(), props.clone()));
        }
        self.renders(owner, component.to_owned(), false);
    }

    fn renders(&mut self, owner: String, component: String, is_page: bool) {
        match &mut self.plugin {
            Some(plugin) => plugin.renders.push((owner, component, is_page)),
            None => self.renders.push((owner, component, is_page)),
        }
    }

    pub(crate) fn asset_module(&mut self, module: &mut AssetModule) {
        if let Some(plugin) = &mut self.plugin {
            module.plugin = Some(plugin.id);
            plugin.modules.push(PluginModule {
                name: module.name(),
                target: module.target,
                components: module.components.clone(),
                pages: module.pages.clone(),
                schema: module.schema,
            });
        }
    }

    pub(crate) fn start_plugin(&mut self, id: &'static str, name: &'static str, schema: u32) -> bool {
        if let Some((_, other)) = self.plugins.iter().find(|(other, _)| *other == id) {
            self.problems.push(if *other == name {
                format!("the `{id}` plugin ({name}) is added twice: add it once")
            } else {
                format!("the plugins {other} and {name} share the ID `{id}`: give each its own")
            });
            return false;
        }
        self.plugins.push((id, name));
        if schema != schema::VERSION {
            self.problems.push(format!(
                "the `{id}` plugin ({name}) was built for schema version {schema}, but this Halogen's is version {}: \
                 update it to a release built for version {}",
                schema::VERSION,
                schema::VERSION,
            ));
            return false;
        }
        self.plugin = Some(PluginScope {
            id,
            schema,
            problems: self.problems.len(),
            renders: Vec::new(),
            modules: Vec::new(),
        });
        true
    }

    pub(crate) fn end_plugin(&mut self, renderer: Option<&PanelRenderer>) {
        let Some(plugin) = self.plugin.take() else {
            return;
        };
        let id = plugin.id;
        for problem in &mut self.problems[plugin.problems..] {
            *problem = within(problem, |problem| format!("the `{id}` plugin: {problem}"));
        }
        let schema = plugin.schema;
        for module in &plugin.modules {
            let name = &module.name;
            match module.schema {
                Some(built) if built == schema => {}
                Some(built) => self.problems.push(format!(
                    "the `{id}` plugin says its bundle was built for schema version {schema}, but its asset module \
                     `{name}` lists version {built}: rebuild the bundle with the `@halogenhq/core` of this Halogen, \
                     and set the plugin's `SCHEMA` and the module's `schema` to its version"
                )),
                None => self.problems.push(format!(
                    "the `{id}` plugin's asset module `{name}` doesn't say which schema version its bundle was built \
                     for: list it, as in `.schema({schema})`"
                )),
            }
        }
        let has_renderer_module =
            renderer.is_some_and(|renderer| plugin.modules.iter().any(|module| module.target.is_of(renderer.id())));
        let loaded: Vec<_> = plugin
            .modules
            .iter()
            .filter(|module| {
                renderer.is_none_or(|renderer| module.target.is_loaded_by(renderer.id(), has_renderer_module))
            })
            .collect();
        for (owner, component, is_page) in plugin.renders {
            let listed = loaded.iter().any(|module| {
                if is_page {
                    module.pages.contains(&component.as_str())
                } else {
                    module.components.contains(&component.as_str())
                }
            });
            if listed {
                continue;
            }
            let method = if is_page { "pages" } else { "components" };
            self.problems.push(match renderer {
                Some(renderer) if has_renderer_module => format!(
                    "the `{id}` plugin's {owner} renders the component `{component}`, which its asset modules for the \
                     renderer `{}` don't list: list it there, as in `AssetModule::new({}, url).{method}([\"{component}\"])`, \
                     since a panel loads a plugin's custom-element modules only on a renderer that the plugin has no \
                     module of",
                    renderer.id(),
                    renderer.name(),
                ),
                Some(renderer) => format!(
                    "the `{id}` plugin's {owner} renders the component `{component}`, which none of the plugin's \
                     asset modules for the renderer `{}` or for custom elements lists: register it in one, and list \
                     it, as in `AssetModule::new({}, url).{method}([\"{component}\"])` or \
                     `AssetModule::new(CustomElements, url).{method}([\"{component}\"])`",
                    renderer.id(),
                    renderer.name(),
                ),
                None => format!(
                    "the `{id}` plugin's {owner} renders the component `{component}`, which none of the plugin's \
                     asset modules lists: register it in one, and list it, as in \
                     `AssetModule::new(CustomElements, url).{method}([\"{component}\"])`"
                ),
            });
        }
    }

    fn owner(&self, name: &str) -> String {
        match &self.plugin {
            Some(plugin) => format!("{name} of the `{}` plugin", plugin.id),
            None => name.to_owned(),
        }
    }

    fn custom_components(&mut self, name: &str, schema: &impl Serialize) {
        let schema = serde_json::to_value(schema).unwrap_or_default();
        self.custom_colors(name, &schema);
        let mut found = Vec::new();
        host_components(&schema, &mut found);
        let mut rendered = Vec::new();
        for (component, props) in found {
            if !rendered.contains(&component) {
                rendered.push(component.clone());
                self.renders(name.to_owned(), component.clone(), false);
            }
            self.props.push((self.owner(name), component, props));
        }
    }

    pub(crate) fn custom_colors(&mut self, name: &str, schema: &Value) {
        let mut found = Vec::new();
        custom_colors(schema, &mut found);
        for color in found {
            let entry = (self.owner(name), color);
            if !self.colors.contains(&entry) {
                self.colors.push(entry);
            }
        }
    }

    pub(crate) fn props_of<'a>(&'a self, component: &'a str) -> impl Iterator<Item = (&'a str, &'a Value)> {
        self.props
            .iter()
            .filter(move |(_, name, _)| name == component)
            .map(|(owner, _, props)| (owner.as_str(), props))
    }

    fn custom_widgets<U, F>(&mut self, name: &str, widgets: &[WidgetConfiguration<U, F>]) {
        for widget in widgets {
            if let Some(component) = widget.custom_component() {
                self.renders(
                    format!("{name}'s widget `{}`", widget.name()),
                    component.to_owned(),
                    false,
                );
            }
        }
    }

    fn unlabeled(&mut self, name: &str, unlabeled: &[String], example: &str) {
        if !unlabeled.is_empty() {
            self.problems.push(format!(
                "{name} has an empty label on {}: give each a label, as in `.label(\"{example}\")`",
                unlabeled.join(", "),
            ));
        }
    }

    pub(crate) fn slug_problems(&self, own: &[&str]) -> Vec<String> {
        let mut problems = Vec::new();
        for (index, (owner, slug)) in self.slugs.iter().enumerate() {
            if self.slugs[..index].iter().any(|(_, other)| other == slug) {
                continue;
            }
            if !slug.is_empty() && !slug.split('/').all(crate::custom::is_segment) {
                problems.push(format!(
                    "{owner}'s slug `{slug}` isn't in kebab case, lowercase ASCII letters and digits joined by dashes: \
                     give it one that is"
                ));
            }
            let owners: Vec<&str> = self
                .slugs
                .iter()
                .filter(|(_, other)| other == slug)
                .map(|(owner, _)| owner.as_str())
                .collect();
            // The panel's own paths may go on after their first segment, which a parameter would stand beside.
            let path = crate::custom::fixed_path(slug);
            let first = path.split('/').next().filter(|_| path != slug).unwrap_or(slug);
            if PANEL_SEGMENTS.contains(&first) || own.contains(&first) {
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

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct BootError {
    path: Cow<'static, str>,
    pub(crate) problems: Vec<String>,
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

impl<U: PanelUser> panel::AnyPanel<U> {
    pub(crate) fn check(&self) -> Result<(), BootError> {
        self.check_with(None)
    }

    pub(crate) fn check_with(&self, config: Option<&Config>) -> Result<(), BootError> {
        let problems = [
            self.checks.problems.clone(),
            panel::identity::problems(self),
            panel::assets::problems(self, config),
            panel::files::problems(self, config),
            panel::branding::problems(self, config),
            panel::http::problems(self),
            panel::auth::problems(self, config),
            panel::ai::problems(self, config),
            crate::tenancy::problems(self),
            crate::navigation::problems(self),
            crate::cluster::problems(self),
            panel::pages::problems(self),
            panel::features::problems(self),
            panel::notifications::problems(self),
            panel::locale::problems(self),
            panel::abilities::problems(self),
        ]
        .concat();
        if problems.is_empty() {
            return Ok(());
        }
        Err(BootError {
            path: self.path.clone(),
            problems,
        })
    }
}

pub(crate) fn short_name<T: ?Sized>() -> &'static str {
    short(std::any::type_name::<T>())
}

pub(crate) fn short(name: &str) -> &str {
    let path = name.split('<').next().unwrap_or(name);
    path.rsplit("::").next().unwrap_or_default()
}

fn host_components(value: &Value, found: &mut Vec<(String, Value)>) {
    match value {
        Value::Object(object) => {
            if let (Some(Value::String(component)), Some(Value::String(_))) =
                (object.get("component"), object.get("custom"))
            {
                found.push((component.clone(), object.get("props").cloned().unwrap_or_default()));
            }
            for value in object.values() {
                host_components(value, found);
            }
        }
        Value::Array(values) => {
            for value in values {
                host_components(value, found);
            }
        }
        _ => {}
    }
}

fn custom_colors(value: &Value, found: &mut Vec<String>) {
    match value {
        Value::Object(object) => {
            for (key, value) in object {
                match value {
                    Value::String(color)
                        if (key == "color" || key.ends_with("Color")) && color.starts_with("custom:") =>
                    {
                        found.push(color.clone());
                    }
                    value => custom_colors(value, found),
                }
            }
        }
        Value::Array(values) => {
            for value in values {
                custom_colors(value, found);
            }
        }
        _ => {}
    }
}

pub(crate) fn and_list(items: &[&str]) -> String {
    match items {
        [] => String::new(),
        [one] => (*one).to_owned(),
        [init @ .., last] => format!("{} and {last}", init.join(", ")),
    }
}

fn unlabeled(schema: &schema::Resource) -> Vec<String> {
    let mut unlabeled = Vec::new();
    if is_blank(&schema.navigation_label) {
        unlabeled.push("its navigation label".to_owned());
    }
    for component in &schema.form.components {
        unlabeled_fields(&component.component, &component.props, "the form", &mut unlabeled);
    }
    unlabeled.extend(unlabeled_table(&schema.table));
    unlabeled
}

fn unlabeled_table(table: &schema::Table) -> Vec<String> {
    let mut unlabeled = Vec::new();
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

fn unlabeled_actions(items: &[ActionItem], unlabeled: &mut Vec<String>) {
    let actions = items.iter().flat_map(ActionItem::actions);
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

// A `Hidden` field shows nothing, so it needs no label.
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
    fn a_type_is_named_without_its_path_or_its_generic_arguments() {
        assert_eq!(short_name::<Post>(), "Post");
        assert_eq!(short_name::<Vec<Post>>(), "Vec");
        assert_eq!(short_name::<Option<std::sync::Arc<str>>>(), "Option");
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
                group: vec![action("archive", "").into()],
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
            ..BootChecks::default()
        }
    }

    #[test]
    fn a_slug_outside_kebab_case_is_a_problem() {
        let checks = slugs(&[
            ("ReportsPage", "Http_Logs"),
            ("SettingsCluster", "settings"),
            ("SeoPage", "settings/seo"),
            ("MediaFileResource", "media/cafés"),
            ("Dashboard", ""),
        ]);
        assert_eq!(
            checks.slug_problems(&["login"]),
            [
                "ReportsPage's slug `Http_Logs` isn't in kebab case, lowercase ASCII letters and digits joined by \
                 dashes: give it one that is",
                "MediaFileResource's slug `media/cafés` isn't in kebab case, lowercase ASCII letters and digits \
                 joined by dashes: give it one that is",
            ]
        );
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
            checks.slug_problems(&["login"]),
            [
                "PostResource, ArticleResource and PostsPage share the slug `posts`, so only the first would be \
              reachable: give each its own"
            ]
        );
    }

    #[test]
    fn the_activity_page_takes_its_slug_when_the_panel_lists_the_activity_log() {
        let checks = slugs(&[("ActivityResource", "activity")]);
        assert_eq!(
            checks.slug_problems(&["login", "activity"]),
            [
                "ActivityResource's slug `activity` is one of the panel's own paths, whose routes would shadow it: \
                 give it another"
            ]
        );
        assert!(checks.slug_problems(&["login"]).is_empty());
    }

    #[test]
    fn a_slug_of_the_password_confirmation_page_is_a_problem() {
        let checks = slugs(&[("ConfirmPasswordPage", "confirm-password")]);
        assert_eq!(
            checks.slug_problems(&["login"]),
            [
                "ConfirmPasswordPage's slug `confirm-password` is one of the panel's own paths, whose routes would \
                 shadow it: give it another"
            ]
        );
    }

    #[test]
    fn a_slug_of_the_panels_own_paths_or_its_login_pages_is_a_problem() {
        let checks = slugs(&[("LoginResource", "login"), ("UploadsPage", "uploads")]);
        assert_eq!(
            checks.slug_problems(&["login"]),
            [
                "LoginResource's slug `login` is one of the panel's own paths, whose routes would shadow it: give it \
              another",
                "UploadsPage's slug `uploads` is one of the panel's own paths, whose routes would shadow it: give it \
              another",
            ]
        );
    }

    #[test]
    fn the_report_lists_every_problem_under_the_panels_path() {
        let error = BootError {
            path: "/admin".into(),
            problems: vec!["one".into(), "two".into()],
        };
        assert_eq!(error.to_string(), "the panel at `/admin` can't boot:\n- one\n- two");
    }
}
