//! The checks a panel passes before it serves a request. As the panel's builder adds each resource,
//! page, dashboard and item, it notes what is wrong with it rather than panicking, and the panel's
//! boot then fails once, with a report of every problem: slugs that two resources or pages share or
//! that the panel's own routes take, empty labels, relationships whose related model has no
//! resource, actions of one page that share a key binding, and what each resource's `new` found,
//! such as a field it can't save or a cursor sort by a nullable column. Each component that the
//! panel renders, in its custom fields, columns, entries, widgets, pages and render hooks, must be
//! listed by an asset module that the panel loads. A [`Plugin`](crate::Plugin)'s problems name the
//! plugin, and so do those of its ID, of its schema version, which its asset modules' bundles must
//! have been built for, and of the components it renders that its own modules don't list. With the
//! application's final configuration, the boot also checks the disks of the panel's files, which
//! must be configured and private, and the files of its asset modules, which must be in the public
//! directory. The panel's [`Renderer`](crate::Renderer) must be chosen, built for this schema
//! version, and its bundle must hold every file of the contract and every shared module's entry.
//! [`assert_panel_boots`](crate::testing::assert_panel_boots) runs the same checks in a test.

use std::any::TypeId;
use std::borrow::Cow;
use std::fmt;

use laravel::auth::Authenticatable;
use laravel::config::Config;
use laravel::config::filesystems::{DiskConfig, Filesystems};
use serde::Serialize;
use serde_json::{Map, Value};

use crate::cluster::ClusterInfo;
use crate::custom::{CustomPage, RegisteredPage};
use crate::dashboard::{Dashboard, RegisteredDashboard};
use crate::import::Importer;
use crate::page::{AnyPage, Page, Registered, SubPage};
use crate::plugin::{AssetModule, Target};
use crate::renderer::PanelRenderer;
use crate::resource::Resource;
use crate::schema::{self, ActionItem, names};
use crate::widgets::WidgetConfiguration;

/// The first segments of the panel's own paths besides its login pages', whose slugs the panel sets.
/// A fixed segment beats a resource's or a page's `/{slug}` whatever the method, so a slug among them
/// would answer the panel's route, or a `405` for another method.
pub(crate) const RESERVED_SLUGS: [&str; 23] = [
    "api",
    "logout",
    "auth",
    "email-change",
    "impersonation",
    "uploads",
    "verify-email",
    "password",
    "confirm-password",
    "database-notifications",
    "multi-factor-authentication",
    "queued-runs",
    "global-search",
    "mcp",
    "oauth",
    "access-tokens",
    "ai-clients",
    "locale",
    "broadcasting",
    "user-menu",
    "tenant-menu",
    "csp-reports",
    "ready",
];

/// What the panel's builder found as it added each resource, page, dashboard and item.
#[derive(Debug, Clone, Default)]
pub(crate) struct BootChecks {
    /// The type that takes each slug, as `("PostResource", "posts")`, in the order they were added.
    slugs: Vec<(String, String)>,
    /// The problems of what was added, each naming what it is in.
    problems: Vec<String>,
    /// The plugins, as `("redirects", "Redirects")`, in the order they registered.
    plugins: Vec<(&'static str, &'static str)>,
    /// The plugin whose `register` is adding to the panel, if any.
    plugin: Option<PluginScope>,
    /// The components and page components that the host renders, as `(owner, name, is_page)`.
    renders: Vec<(String, String, bool)>,
    /// The props that the panel gives the components of its asset modules, the host's and its
    /// plugins', as `(owner, component, props)`: those of its custom fields, columns and entries, and
    /// of its render hooks whose props are set once.
    props: Vec<(String, String, Value)>,
    /// The settings of one value that the builder set, each with the plugin that set it first, or
    /// `None` for the host.
    settings: Vec<(&'static str, Option<&'static str>)>,
    /// The registered colors that the schemas name, as `(owner, "custom:teal")`, which the panel's
    /// colors or its theme presets' must register.
    colors: Vec<(String, String)>,
    /// The channels of the host's events that the resources' lists follow, as `(owner, channel)`.
    live_channels: Vec<(String, &'static str)>,
}

/// What the plugin that is registering has added so far.
#[derive(Debug, Clone)]
struct PluginScope {
    id: &'static str,
    /// The schema version that the plugin says its bundles were built for.
    schema: u32,
    /// The number of problems before the plugin registered, from which on they are the plugin's.
    problems: usize,
    /// The components and page components that it renders, as `(owner, name, is_page)`.
    renders: Vec<(String, String, bool)>,
    /// Its asset modules.
    modules: Vec<PluginModule>,
}

/// An asset module of a plugin, as its boot checks it: its name, its target, what it lists, and the
/// schema version that its bundle was built for.
#[derive(Debug, Clone)]
struct PluginModule {
    name: String,
    target: Target,
    components: Vec<&'static str>,
    pages: Vec<&'static str>,
    schema: Option<u32>,
}

impl BootChecks {
    /// Notes the resource that the type `name` builds: its slug, what its `new` found, and its empty
    /// labels and action modals' relationship selects that its form has none like.
    pub(crate) fn resource<U: 'static>(&mut self, name: &str, resource: &dyn Resource<U>) {
        self.slugs
            .push((self.owner(name), resource.identity().slug().to_owned()));
        self.problems.extend_from_slice(resource.identity().problems());
        let schema = resource.schema().declared();
        self.custom_components(name, &schema);
        for event in resource.schema().live_events() {
            self.live_channels.push((self.owner(name), event.channel()));
        }
        self.custom_widgets(name, resource.schema().header_widgets());
        self.custom_widgets(name, resource.schema().footer_widgets());
        self.problems.extend(crate::widgets::placement_problems(
            name,
            resource.schema().header_widgets(),
            resource.schema().footer_widgets(),
        ));
        self.unlabeled(name, &unlabeled(&schema), "Title");
        self.problems.extend(crate::action::key_binding::resource_problems(
            name,
            &schema.table,
            &resource.schema().page_headers(),
        ));
        self.problems.extend(crate::table::action_problems(
            name,
            &schema.table,
            &resource.schema().page_headers(),
        ));
        self.problems
            .extend(crate::table::filters_form_problems(name, &schema.table));
        self.problems.extend(crate::table::columns::editable_problems(
            name,
            &schema.table,
            &resource.schema().form_fields(),
        ));
        self.problems.extend(crate::action::form_action::problems::<U>(
            &format!("{name}'s form"),
            &resource.schema().form_actions(),
        ));
        let unrelated = crate::action::unrelated_selects(&schema);
        if !unrelated.is_empty() {
            self.problems.push(format!(
                "{name}'s form has no relationship select of the same column and title as {}: an action's \
                 relationship select chooses among the records that the form's does",
                unrelated.join(", "),
            ));
        }
    }

    /// Notes the cluster that a resource or a page brings along: its slug.
    pub(crate) fn cluster(&mut self, cluster: &ClusterInfo) {
        self.slugs.push((self.owner(cluster.name()), cluster.slug.to_owned()));
    }

    /// Notes the schema page `P`: its slug, its empty labels, and what its form needs that a page hasn't.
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

    /// Notes the custom page `P`: its slug, its title, its component's name and its header actions'
    /// labels and key bindings.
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

    /// Notes the dashboard `D`: its slug, or for the home dashboard, the paths that its options and
    /// header actions take at the panel's root, its custom widgets, its filters' and header actions'
    /// empty labels, their key bindings, and what its filters need that a dashboard hasn't.
    pub(crate) fn dashboard<D: Dashboard>(&mut self, dashboard: &RegisteredDashboard<D>) {
        let name = short_name::<D>();
        let owner = self.owner(name);
        match RegisteredDashboard::<D>::is_home() {
            true => self
                .slugs
                .extend(["", "actions", "fields"].map(|slug| (owner.clone(), slug.to_owned()))),
            false => self.slugs.push((owner, AnyPage::slug(dashboard).to_owned())),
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

    /// Notes the widget that the panel adds to its home dashboard: the component of a custom widget,
    /// and a placement on a resource's page, which a dashboard has none of.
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

    /// Notes a problem of the panel's own configuration.
    pub(crate) fn problem(&mut self, problem: String) {
        self.problems.push(problem);
    }

    /// Notes that the builder sets `setting`, a setting of one value such as `density`, which a plugin
    /// may set only when neither the host nor another plugin did: plugins register after the host's
    /// builder, so the plugin's value would replace the host's.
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

    /// Notes that `owner`, such as a render hook, renders the asset module's component `component`,
    /// with `props` when they are set once.
    pub(crate) fn component(&mut self, owner: String, component: &str, props: Option<&Value>) {
        if let Some(props) = props {
            self.props
                .push((self.owner(&owner), component.to_owned(), props.clone()));
        }
        self.renders(owner, component.to_owned(), false);
    }

    /// Notes that `owner` renders the asset module's component, or page component, `component`: the
    /// plugin's, when a plugin adds it, or else the host's.
    fn renders(&mut self, owner: String, component: String, is_page: bool) {
        match &mut self.plugin {
            Some(plugin) => plugin.renders.push((owner, component, is_page)),
            None => self.renders.push((owner, component, is_page)),
        }
    }

    /// Notes the asset module `module`'s target and what it lists, when a plugin adds it, and marks
    /// it as the plugin's.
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

    /// Starts the registration of the plugin `name`, whose ID is `id`, built for the schema version
    /// `schema`: what is added until [`end_plugin`](Self::end_plugin) is the plugin's. False, with
    /// the problem, when another plugin has the ID or the plugin was built for another version, so
    /// that it doesn't register.
    pub(crate) fn start_plugin(&mut self, id: &'static str, name: &'static str, schema: u32) -> bool {
        if let Some((_, other)) = self.plugins.iter().find(|(other, _)| *other == id) {
            self.problems.push(match *other == name {
                true => format!("the `{id}` plugin ({name}) is added twice: add it once"),
                false => format!("the plugins {other} and {name} share the ID `{id}`: give each its own"),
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

    /// Ends the registration of the plugin that [`start_plugin`](Self::start_plugin) started, in a
    /// panel that `renderer` draws: its problems name it, with those of its asset modules whose
    /// bundles weren't built for the schema version that the plugin says, and of the components it
    /// renders that none of the asset modules it loads lists: its modules for that renderer, or else
    /// its custom-element modules. Without a renderer, which is a problem of its own, every module
    /// counts.
    pub(crate) fn end_plugin(&mut self, renderer: Option<&PanelRenderer>) {
        let Some(plugin) = self.plugin.take() else {
            return;
        };
        let id = plugin.id;
        for problem in &mut self.problems[plugin.problems..] {
            *problem = format!("the `{id}` plugin: {problem}");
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
            let listed = loaded.iter().any(|module| match is_page {
                true => module.pages.contains(&component.as_str()),
                false => module.components.contains(&component.as_str()),
            });
            if listed {
                continue;
            }
            let method = if is_page { "pages" } else { "components" };
            self.problems.push(match renderer {
                Some(renderer) if has_renderer_module => format!(
                    "the `{id}` plugin's {owner} renders the component `{component}`, which its asset modules for the \
                     renderer `{}` don't list: list it there, as in `AssetModule::new::<{}>(url).{method}([\"{component}\"])`, \
                     since a panel loads a plugin's custom-element modules only on a renderer that the plugin has no \
                     module of",
                    renderer.id(),
                    renderer.name(),
                ),
                Some(renderer) => format!(
                    "the `{id}` plugin's {owner} renders the component `{component}`, which none of the plugin's \
                     asset modules for the renderer `{}` or for custom elements lists: register it in one, and list \
                     it, as in `AssetModule::new::<{}>(url).{method}([\"{component}\"])` or \
                     `AssetModule::new::<CustomElements>(url).{method}([\"{component}\"])`",
                    renderer.id(),
                    renderer.name(),
                ),
                None => format!(
                    "the `{id}` plugin's {owner} renders the component `{component}`, which none of the plugin's \
                     asset modules lists: register it in one, and list it, as in \
                     `AssetModule::new::<CustomElements>(url).{method}([\"{component}\"])`"
                ),
            });
        }
    }

    /// `name`, with the plugin that adds it, if any.
    fn owner(&self, name: &str) -> String {
        match &self.plugin {
            Some(plugin) => format!("{name} of the `{}` plugin", plugin.id),
            None => name.to_owned(),
        }
    }

    /// Notes the custom fields, columns and entries of `schema`, which `name` adds, with their props,
    /// and the registered colors that it names.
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

    /// Notes the registered colors that `schema`, which `name` adds, names.
    fn custom_colors(&mut self, name: &str, schema: &Value) {
        let mut found = Vec::new();
        custom_colors(schema, &mut found);
        for color in found {
            let entry = (self.owner(name), color);
            if !self.colors.contains(&entry) {
                self.colors.push(entry);
            }
        }
    }

    /// The props that the panel gives the component `component` of an asset module, by their owner.
    #[cfg_attr(not(feature = "contract-checks"), allow(dead_code))]
    pub(crate) fn props_of<'a>(&'a self, component: &'a str) -> impl Iterator<Item = (&'a str, &'a Value)> {
        self.props
            .iter()
            .filter(move |(_, name, _)| name == component)
            .map(|(owner, _, props)| (owner.as_str(), props))
    }

    /// Notes the components of the custom widgets of `widgets`, which `name` shows.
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

    /// The slugs that the panel's own paths take, with `own`, its login pages' and its Activity
    /// page's, those that two resources or pages share, and those of a segment that isn't in kebab case,
    /// as the contract's naming rule makes every wire ID. The macros refuse a declared slug at compile
    /// time; this catches those that only the running panel knows: a custom page's or a dashboard's
    /// `SLUG`, a page's slug in `page_with`, and a store-backed resource's from its row type.
    fn slug_problems(&self, own: &[&str]) -> Vec<String> {
        let mut problems = Vec::new();
        for (index, (owner, slug)) in self.slugs.iter().enumerate() {
            if self.slugs[..index].iter().any(|(_, other)| other == slug) {
                continue;
            }
            if !slug.is_empty() && !slug.split('/').all(names::is_kebab) {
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
            if RESERVED_SLUGS.contains(&slug.as_str()) || own.contains(&slug.as_str()) {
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
    path: Cow<'static, str>,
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

impl<U: Authenticatable + Serialize> crate::panel::AnyPanel<U> {
    /// What keeps the panel's MCP server from authenticating anyone: no credential that it could
    /// accept, or an OAuth server without its tables, or tables without the server.
    fn ai_problems(&self) -> Vec<String> {
        let mut problems = Vec::new();
        let has_oauth = self.mcp.as_ref().is_some_and(|mcp| mcp.has_oauth);
        if let Some(mcp) = &self.mcp {
            if self.access_tokens.is_none() && !mcp.has_oauth {
                problems.push(
                    "its MCP server accepts no credential: keep personal access tokens with `.access_tokens::<S>()`, \
                     or turn OAuth on with `Mcp::new().oauth()`"
                        .to_owned(),
                );
            }
            if mcp.has_dynamic_client_registration && !mcp.has_oauth {
                problems.push(
                    "it lets clients register without an authorization server: add `.oauth()` to its `Mcp`".to_owned(),
                );
            }
            problems.extend(self.page_action_problems("its MCP server opens", &mcp.actions));
        }
        if has_oauth && self.oauth.is_none() {
            problems.push(
                "its MCP server turns OAuth on without the server's tables: name them with `.oauth_store::<S>()`, \
                 which `halogen:install --ai` writes"
                    .to_owned(),
            );
        }
        if !has_oauth && self.oauth.is_some() {
            problems.push(
                "it names the OAuth server's tables, but no MCP server turns OAuth on: add `.mcp(Mcp::new().oauth())`"
                    .to_owned(),
            );
        }
        problems
    }

    /// The page actions of `names`, which an interface such as the API serves, that no page of the
    /// panel runs, or that several pages run, so that the interface can't tell which page's checks
    /// apply.
    fn page_action_problems(&self, interface: &str, names: &[&'static str]) -> Vec<String> {
        let mut problems = Vec::new();
        for name in names {
            let pages: Vec<&str> = self
                .page_actions
                .iter()
                .filter(|runner| (runner.names)(self).iter().any(|action| action == name))
                .filter_map(|runner| {
                    let page = self.pages.iter().find(|page| page.page_type() == runner.page)?;
                    Some(page.slug())
                })
                .collect();
            match pages.as_slice() {
                [] => problems.push(format!(
                    "{interface} the action `{name}`, which no page of the panel runs: add it to a page's header \
                     actions, or drop `.action::<A>()`"
                )),
                [_] => {}
                pages => problems.push(format!(
                    "{interface} the action `{name}`, which the pages {} all run: keep it in one page's header",
                    pages
                        .iter()
                        .map(|page| format!("`{page}`"))
                        .collect::<Vec<_>>()
                        .join(", ")
                )),
            }
        }
        problems
    }

    /// What a panel [without UI](crate::Panel::without_ui) has that only a browser opens, and whether it
    /// serves anything at all.
    fn ui_problems(&self) -> Vec<String> {
        if self.has_ui {
            return Vec::new();
        }
        let mut problems = Vec::new();
        if self.api.is_none() && self.mcp.is_none() {
            problems.push(
                "it has no UI and serves neither an API nor an MCP server: add `.api(Api::new())` or \
                 `.mcp(Mcp::new())`, or drop `without_ui()`"
                    .to_owned(),
            );
        }
        let pages: Vec<String> = self
            .pages
            .iter()
            .filter(|page| page.as_cluster().is_none())
            .map(|page| format!("`{}`", page.slug()))
            .collect();
        if !pages.is_empty() {
            problems.push(format!(
                "it has no UI, where its pages {} would show: drop them, or drop `without_ui()`",
                pages.join(", ")
            ));
        }
        let browser_parts = [
            (!self.widgets.is_empty(), "widgets"),
            (
                !self.navigation_items.is_empty()
                    || !self.navigation_groups.is_empty()
                    || self.navigation_with.is_some(),
                "a navigation",
            ),
            (!self.user_menu_groups.is_empty(), "user menu items"),
            (self.login.is_some(), "a login page"),
            (self.password_reset.is_some(), "a password reset"),
            (self.registration.is_some(), "a sign-up page"),
            (self.social_login.is_some(), "a social login"),
            (self.verification.is_some(), "an email verification"),
            (self.email_change.is_some(), "an email change verification"),
            (self.impersonation.is_some(), "an impersonation"),
            (
                self.multi_factor_authentication.is_some(),
                "a multi-factor authentication",
            ),
            (self.guest_access, "guest access"),
            (self.broadcasting, "broadcasting to the browser"),
        ];
        for (has, part) in browser_parts {
            if has {
                problems.push(format!(
                    "it has no UI, but has {part}, which only a browser opens: drop it, or drop `without_ui()`"
                ));
            }
        }
        problems
    }

    /// What keeps the panel's HTTP API from serving: no credential that it takes, a resource whose
    /// slug its own paths shadow, an action of a page that no page or several run, and a search whose
    /// results lead to pages that a panel without UI has none of.
    fn api_problems(&self) -> Vec<String> {
        let Some(api) = &self.api else {
            return Vec::new();
        };
        let mut problems = Vec::new();
        if !crate::api::auth::takes_credentials(self) {
            problems.push(
                "its API takes personal access tokens, which the panel keeps none of: add \
                 `.access_tokens::<S>()`, with the model that `halogen:install --ai` writes"
                    .to_owned(),
            );
        }
        for resource in &self.resources {
            let slug = resource.identity().slug();
            if resource.schema().api_access().is_open() && crate::api::routes::SEGMENTS.contains(&slug) {
                problems.push(format!(
                    "the `{slug}` resource opens to the API, whose own `/{slug}` path would shadow it: give it \
                     another slug"
                ));
            }
        }
        problems.extend(self.page_action_problems("its API serves", &api.actions));
        if api.has_search && !self.has_ui {
            problems.push(
                "its API searches the records with the global search, whose results lead to pages that a panel \
                 without UI has none of: drop `.search()`"
                    .to_owned(),
            );
        }
        problems
    }

    /// Checks that the panel can boot: what its builder noted, its slugs, the related models of its
    /// resources' relationships and relation managers, which need resources of their own to scope and
    /// authorize the records they offer and write, and its locale's messages.
    pub(crate) fn check(&self) -> Result<(), BootError> {
        self.check_with(None)
    }

    /// Checks that the panel can boot, as [`check`](Self::check) does, and with the application's
    /// final `config`, that the disks of its files are configured and private, and that the files of
    /// its asset modules and its theme are in the public directory.
    pub(crate) fn check_with(&self, config: Option<&Config>) -> Result<(), BootError> {
        let mut problems = self.checks.problems.clone();
        match &self.renderer {
            Some(_) if !self.has_ui => problems.push(
                "it has no UI, so no renderer draws it: drop `.renderer::<R>()`, or drop `without_ui()`".to_owned(),
            ),
            None if !self.has_ui => {}
            Some(renderer) => {
                problems.extend(renderer.problems());
                for module in self.asset_modules.iter().filter(|module| module.plugin.is_none()) {
                    if let Target::Renderer { id, name } = module.target
                        && id != renderer.id()
                    {
                        problems.push(format!(
                            "the asset module `{}` is written for the renderer `{id}` ({name}), but the panel's \
                             renderer is `{}` ({}): build it for the panel's renderer, as \
                             `AssetModule::new::<{}>(url)`, or as custom elements",
                            module.name(),
                            renderer.id(),
                            renderer.name(),
                            renderer.name(),
                        ));
                    }
                }
            }
            None => problems.push(
                "no renderer draws its pages: choose one with `.renderer::<R>()`, where `R` is the type that a \
                 renderer crate exports"
                    .to_owned(),
            ),
        }
        problems.extend(self.manifest_problems());
        let stylesheets = self.stylesheets();
        problems.extend(
            stylesheets
                .iter()
                .filter_map(|stylesheet| stylesheet.problem(&self.content_security_policy)),
        );
        if let Some(config) = config {
            problems.extend(
                stylesheets
                    .iter()
                    .filter_map(|stylesheet| stylesheet.file_problem(&config.app)),
            );
            problems.extend(self.files_disk_problems(&config.filesystems));
            problems.extend(
                self.loaded_modules()
                    .filter_map(|module| module.file_problem(&config.app)),
            );
            problems.extend(
                self.branding
                    .host_theme
                    .as_ref()
                    .and_then(|theme| theme.file_problem(&config.app)),
            );
        }
        problems.extend(crate::theme::problems(self));
        problems.extend(self.color_problems());
        problems.extend(self.live_channel_problems());
        problems.extend(self.multi_factor_authentication_problems());
        problems.extend(self.ai_problems());
        problems.extend(self.ui_problems());
        problems.extend(self.api_problems());
        problems.extend(self.tenancy_problems());
        problems.extend(crate::tenancy::ownership::panel_problems(self));
        problems.extend(crate::navigation::problems(self));
        problems.extend(crate::cluster::problems(self));
        let auth = &self.auth_slugs;
        // The Activity page's route, which the panel registers before its resources'.
        let activity = self
            .activity_log
            .as_ref()
            .and_then(|log| log.page.as_ref())
            .map(|_| "activity");
        let own: Vec<&str> = [
            &auth.login,
            &auth.request_password_reset,
            &auth.reset_password,
            &auth.registration,
        ]
        .into_iter()
        .map(|slug| slug.as_ref())
        .chain(activity)
        .collect();
        problems.extend(self.checks.slug_problems(&own));
        if self.social_login.is_some() && self.login.is_none() {
            problems.push(
                "it has a social login and no login page, where its buttons show: drop `without_login()`".to_owned(),
            );
        }
        if let Some(dashboard) = &self.dashboard {
            problems.extend(dashboard.panel_widget_problems(&self.widgets));
        }
        if self.dashboard.is_some() && self.home_url.is_some() {
            problems.push(
                "it has a home dashboard and a `home_url`, which both claim the panel's own path: give the dashboard \
                 a slug, or drop the `home_url`"
                    .to_owned(),
            );
        }
        for page in &self.pages {
            for (field, model) in page.related_models() {
                if self.resource_of(model).is_none() {
                    problems.push(format!(
                        "the `{}` page's `{field}` relates to a model that the panel has no resource for: add that \
                         model's resource, whose query scope and policy bound the records it offers",
                        page.slug(),
                    ));
                }
            }
            if page
                .table_model()
                .is_some_and(|model| self.resource_of(model).is_none())
            {
                problems.push(format!(
                    "the `{}` page's table lists the records of a model that the panel has no resource for: add \
                     that model's resource, whose table and policy the page's table follows",
                    page.slug(),
                ));
            }
        }
        for resource in &self.resources {
            for page in resource.navigation().sub_navigation() {
                let SubPage::Page(page) = page.kind() else {
                    continue;
                };
                for (field, model) in page.related_models() {
                    if self.resource_of(model).is_none() {
                        problems.push(format!(
                            "the `{}` resource's record page `{}`'s `{field}` relates to a model that the panel has \
                             no resource for: add that model's resource, whose query scope and policy bound the \
                             records it offers",
                            resource.identity().slug(),
                            page.slug(),
                        ));
                    }
                }
            }
        }
        for resource in &self.resources {
            if self.collaboration_drafts.is_none()
                && let Some(field) = resource.schema().form_fields().into_iter().find(|field| {
                    field
                        .upload()
                        .and_then(|upload| upload.content())
                        .is_some_and(|content| content.is_collaborative())
                })
            {
                problems.push(format!(
                    "the `{}` resource's `{}` is collaborative, whose drafts the panel keeps: add \
                     `collaboration_drafts::<S>()` to the panel, with the model that `halogen:install --collaboration` \
                     writes",
                    resource.identity().slug(),
                    field.name(),
                ));
            }
            for (field, model) in resource.identity().relationships() {
                if self.resource_of(model).is_none() {
                    problems.push(format!(
                        "the `{}` resource's `{field}` relates to a model that the panel has no resource for: add \
                         that model's resource, whose query scope and policy bound the records it offers and writes",
                        resource.identity().slug(),
                    ));
                }
            }
            for field in resource.schema().form_fields() {
                let Some(options) = field.relationship() else {
                    continue;
                };
                let (Some(form), Some(related)) = (
                    options.create_form(),
                    options.model().and_then(|model| self.resource_of(model)),
                ) else {
                    continue;
                };
                for problem in related.schema().create_option_form_problems(&*form) {
                    problems.push(format!(
                        "the `{}` resource's `{}` creates a record through a form that the `{}` resource can't \
                         save: {problem}",
                        resource.identity().slug(),
                        field.name(),
                        related.identity().slug(),
                    ));
                }
            }
            for manager in resource.schema().relation_managers() {
                let manager = manager.manager();
                problems.extend_from_slice(manager.problems());
                if self.resource_of(manager.related_model()).is_none() {
                    problems.push(format!(
                        "the `{}` resource's relation manager of `{}` manages records of a model that the panel has \
                         no resource for: add that model's resource, whose query scope and policy the manager's \
                         records keep to",
                        resource.identity().slug(),
                        manager.relationship(),
                    ));
                }
            }
            if self.impersonation.is_none() && impersonates(&**resource) {
                problems.push(format!(
                    "the `{}` resource's `ImpersonateAction` acts as another user, which the panel's impersonation \
                     does: add `impersonation()` to the panel",
                    resource.identity().slug(),
                ));
            }
            if self.database_notifications.is_none() {
                if resource.imports().and_then(|imports| imports.importer()).is_some() {
                    problems.push(format!(
                        "the `{}` resource's import tells its user how it went in a database notification: add \
                         `database_notifications` to the panel",
                        resource.identity().slug(),
                    ));
                }
                if resource.exports().is_some_and(|exports| exports.has_queued_export()) {
                    problems.push(format!(
                        "the `{}` resource's export is queued, or writes an XLSX file, whose link a database \
                         notification sends: add `database_notifications` to the panel",
                        resource.identity().slug(),
                    ));
                }
                let slug = resource.identity().slug();
                for action in queued_actions(&**resource) {
                    problems.push(format!(
                        "the `{slug}` resource's `{action}` runs on the queue and tells its user how it went in a \
                         database notification: add `database_notifications` to the panel",
                    ));
                }
                for manager in resource.schema().relation_managers() {
                    let relation = manager.manager().relationship();
                    if manager.manager().importer().is_some() {
                        problems.push(format!(
                            "the `{slug}` resource's relation manager of `{relation}` imports, which tells its user \
                             how it went in a database notification: add `database_notifications` to the panel",
                        ));
                    }
                    if manager.manager().has_queued_export() {
                        problems.push(format!(
                            "the `{slug}` resource's relation manager of `{relation}` queues its export, or writes \
                             an XLSX file, whose link a database notification sends: add `database_notifications` \
                             to the panel",
                        ));
                    }
                    for action in manager.manager().queued_actions() {
                        problems.push(format!(
                            "the `{slug}` resource's relation manager of `{relation}` runs `{action}` on the queue, \
                             which tells its user how it went in a database notification: add \
                             `database_notifications` to the panel",
                        ));
                    }
                }
            }
        }
        problems.extend(self.translator.locale_problems(&self.locale));
        let locales = self.translator.locales();
        problems.extend(self.catalogs.iter().flat_map(|(_, check)| check(&locales)));
        match problems.is_empty() {
            true => Ok(()),
            false => Err(BootError {
                path: self.path.clone(),
                problems,
            }),
        }
    }
}

impl<U: 'static> crate::panel::AnyPanel<U> {
    /// The registered colors that the panel's schemas name and that neither its colors nor its theme
    /// presets' register, and those whose name isn't kebab-case.
    fn color_problems(&self) -> Vec<String> {
        let branding = &self.branding;
        let registered: Vec<&str> = branding
            .colors
            .registered()
            .chain(branding.presets.iter().flat_map(|preset| preset.colors.registered()))
            .collect();
        let mut problems = Vec::new();
        for (owner, color) in &self.checks.colors {
            match serde_json::from_value(Value::String(color.clone())) {
                Ok(schema::Color::Custom(name)) if registered.contains(&name) => {}
                Ok(schema::Color::Custom(name)) => problems.push(format!(
                    "{owner} names the color `{name}`, which the panel doesn't register: add it to the panel's colors, \
                     as `Colors::new().register(\"{name}\", \"#0d9488\")`"
                )),
                _ => problems.push(format!(
                    "{owner} names the color `{color}`, whose name isn't kebab-case: name it with \
                     `Color::custom(\"..\")`, such as `Color::custom(\"teal\")`"
                )),
            }
        }
        problems
    }

    /// The channels of the host's events that the resources' lists follow and that the panel can't
    /// listen on.
    fn live_channel_problems(&self) -> Vec<String> {
        let has_tenants = self.tenancy.is_enabled();
        self.checks
            .live_channels
            .iter()
            .filter_map(|(owner, channel)| {
                let problem = crate::broadcast::live_channel_problem(channel, has_tenants)?;
                Some(format!("{owner}'s list follows the channel `{channel}`, {problem}"))
            })
            .collect()
    }

    /// The problems of the panel's tenancy: a tenant's setting without
    /// [`tenant`](crate::Panel::tenant), a slug attribute of another model than the tenants', guest
    /// access, since a guest belongs to no tenant, a tenant domain beside what shapes a tenant's path,
    /// and a subscription that no billing provider can confirm.
    fn tenancy_problems(&self) -> Vec<String> {
        let tenancy = &self.tenancy;
        let Some((model, model_name)) = tenancy.model() else {
            let settings = [
                tenancy.slug_attribute.map(|_| "`tenant_slug_attribute`"),
                tenancy.route_prefix.as_ref().map(|_| "`tenant_route_prefix`"),
                (!tenancy.menu_items.is_empty()).then_some("`tenant_menu_items`"),
                tenancy.registration.map(|_| "`tenant_registration`"),
                tenancy.profile.map(|_| "`tenant_profile`"),
                tenancy.domain.as_ref().map(|_| "`tenant_domain`"),
                tenancy.billing.as_ref().map(|_| "`tenant_billing_provider`"),
                tenancy
                    .requires_subscription
                    .then_some("`requires_tenant_subscription`"),
            ];
            let settings: Vec<&str> = settings.into_iter().flatten().collect();
            return match settings.is_empty() {
                true => Vec::new(),
                false => vec![format!(
                    "it sets {} without tenants: name them with `.tenant::<T>()`",
                    and_list(&settings)
                )],
            };
        };
        let mut problems = Vec::new();
        if let Some(attribute) = tenancy.slug_attribute
            && attribute.model != model
        {
            problems.push(format!(
                "its tenant slug attribute `{}` is a column of `{}`, not of its tenants' `{model_name}`",
                attribute.column, attribute.model_name,
            ));
        }
        if self.guest_access {
            problems.push(
                "it has tenants and guest access, but a guest belongs to no tenant, under which the panel's pages \
                 answer: drop `guest_access()`"
                    .to_owned(),
            );
        }
        if let Some(domain) = &tenancy.domain {
            let path = [
                tenancy.slug_attribute.map(|_| "`tenant_slug_attribute`"),
                tenancy.route_prefix.as_ref().map(|_| "`tenant_route_prefix`"),
            ];
            let path: Vec<&str> = path.into_iter().flatten().collect();
            if !path.is_empty() {
                problems.push(format!(
                    "its tenants answer on their own hosts, `{domain}`, where {} has no path to shape: drop it, and \
                     find the tenants by their model's route key, as `#[model(route_key = \"slug\")]` sets it",
                    and_list(&path)
                ));
            }
        }
        problems.extend(self.billing_problems(model, model_name));
        problems
    }

    /// The problems of the tenants' billing: a provider of another model than the tenants', a slug
    /// that a page or a resource takes, and a subscription that a panel, a page or a resource requires
    /// without a provider, which nothing could confirm.
    fn billing_problems(&self, model: TypeId, model_name: &str) -> Vec<String> {
        let tenancy = &self.tenancy;
        let mut problems = Vec::new();
        let Some(billing) = &tenancy.billing else {
            let requiring: Vec<String> = tenancy
                .requires_subscription
                .then(|| "the panel".to_owned())
                .into_iter()
                .chain(
                    self.resources
                        .iter()
                        .filter(|resource| {
                            resource
                                .tenancy()
                                .and_then(|tenancy| tenancy.requires_tenant_subscription())
                                .is_some()
                        })
                        .map(|resource| format!("the `{}` resource", resource.identity().slug())),
                )
                .chain(
                    self.pages
                        .iter()
                        .filter(|page| page.requires_tenant_subscription().is_some())
                        .map(|page| format!("the `{}` page", page.slug())),
                )
                .collect();
            if !requiring.is_empty() {
                let verb = match requiring.len() {
                    1 => "says",
                    _ => "say",
                };
                problems.push(format!(
                    "{} {verb} whether a tenant's subscription is required, which no billing provider confirms: \
                     add one with `.tenant_billing_provider(provider)`",
                    and_list(&requiring.iter().map(String::as_str).collect::<Vec<_>>())
                ));
            }
            return problems;
        };
        let (provider_model, provider_model_name) = billing.model();
        if provider_model != model {
            problems.push(format!(
                "its billing provider bills `{provider_model_name}`, not its tenants' `{model_name}`"
            ));
        }
        let slug = tenancy.billing_route_slug.as_ref();
        let taken = self
            .resources
            .iter()
            .map(|resource| resource.identity().slug())
            .chain(self.pages.iter().map(|page| page.slug()))
            .any(|other| other == slug);
        if taken {
            problems.push(format!(
                "its billing page is at `{slug}` under a tenant, which a resource or a page takes too: give the one \
                 or the other another slug, as with `tenant_billing_route_slug`"
            ));
        }
        problems
    }

    /// The problems of the asset modules' manifests: a host's module that lists another schema
    /// version, each component that the host renders and that no module that the panel loads lists,
    /// and each name that two of the modules it loads list, which the page would register twice.
    /// Without a renderer, which is a problem of its own, every module counts.
    fn manifest_problems(&self) -> Vec<String> {
        let mut problems = Vec::new();
        for module in self.asset_modules.iter().filter(|module| module.plugin.is_none()) {
            if let Some(built) = module.schema.filter(|built| *built != schema::VERSION) {
                problems.push(format!(
                    "the asset module `{}` lists schema version {built}, but this Halogen's is version {}: rebuild \
                     it with the `@halogenhq/core` of this Halogen",
                    module.name(),
                    schema::VERSION,
                ));
            }
        }
        let loaded: Vec<&AssetModule> = match self.renderer {
            Some(_) => self.loaded_modules().collect(),
            None => self.asset_modules.iter().collect(),
        };
        if self.renderer.is_some() {
            problems.extend(listed_twice(&loaded));
        }
        for (owner, component, is_page) in &self.checks.renders {
            let listed = loaded.iter().any(|module| match is_page {
                true => module.pages.contains(&component.as_str()),
                false => module.components.contains(&component.as_str()),
            });
            if listed {
                continue;
            }
            let method = if *is_page { "pages" } else { "components" };
            problems.push(format!(
                "{owner} renders the component `{component}`, which none of the panel's asset modules lists: \
                 register it in one, and list it, as in `AssetModule::new::<R>(url).{method}([\"{component}\"])`"
            ));
        }
        problems
    }

    /// The disks of the panel's files that `filesystems` doesn't configure, and those that are public
    /// while the panel doesn't [allow it](Panel::allow_public_files_disk): its own, which defaults to
    /// the default disk, and those that its resources' exports and imports name.
    fn files_disk_problems(&self, filesystems: &Filesystems) -> Vec<String> {
        let mut disks = vec![(
            "the panel's files disk".to_owned(),
            self.files_disk.as_deref().unwrap_or(&filesystems.default),
        )];
        for resource in &self.resources {
            if let Some(disk) = resource.exports().and_then(|exports| exports.export_file_disk()) {
                disks.push((
                    format!("the `{}` resource's export file disk", resource.identity().slug()),
                    disk,
                ));
            }
            if let Some(disk) = resource
                .imports()
                .and_then(|imports| imports.importer())
                .and_then(Importer::file_disk)
            {
                disks.push((
                    format!("the `{}` resource's import file disk", resource.identity().slug()),
                    disk,
                ));
            }
        }
        let mut problems = Vec::new();
        for (owner, name) in disks {
            if !filesystems.disks.contains_key(name) {
                problems.push(format!(
                    "{owner} is `{name}`, which the `filesystems` configuration doesn't have: add the disk, or name \
                     another"
                ));
            } else if !self.allows_public_files_disk && is_public_disk(filesystems, name, 0) {
                problems.push(format!(
                    "{owner} is `{name}`, a public disk, from which anyone with a file's URL would download the users' \
                     uploads, exports and failed import rows: name a private disk, such as `local`, or allow it with \
                     `Panel::allow_public_files_disk`"
                ));
            }
        }
        problems
    }
}

/// The names that two of the `loaded` modules list, as components or pages, which share one
/// registry in the browser, so that the second registration would throw.
fn listed_twice(loaded: &[&AssetModule]) -> Vec<String> {
    let mut problems = Vec::new();
    let mut listed: Vec<(&str, &AssetModule)> = Vec::new();
    for module in loaded {
        for name in module.components.iter().chain(&module.pages) {
            match listed.iter().find(|(other, _)| other == name) {
                Some((_, first)) if !std::ptr::eq(*first, *module) => problems.push(format!(
                    "{} and {} both list `{name}`, which the page loads and would register twice: list it in one \
                     of them",
                    module_owner(first),
                    module_owner(module),
                )),
                Some(_) => {}
                None => listed.push((name, module)),
            }
        }
    }
    problems
}

/// The asset module `module`, with the plugin that added it, if any.
fn module_owner(module: &AssetModule) -> String {
    match module.plugin {
        Some(plugin) => format!("the `{plugin}` plugin's asset module `{}`", module.name()),
        None => format!("the asset module `{}`", module.name()),
    }
}

/// The names of the [queued](crate::ActionDefinition::queued) actions of `resource`'s rows, toolbar
/// and pages' headers.
fn queued_actions<U: 'static>(resource: &dyn Resource<U>) -> Vec<String> {
    let table = resource.schema().declared().table;
    let headers = resource.schema().page_headers();
    crate::action::queued::queued_actions(&[
        table.record_actions,
        table.toolbar_actions,
        headers.index,
        headers.create,
        headers.edit,
        headers.view,
    ])
}

/// Whether `resource`, a resource of the panel's users `U`, offers
/// [`ImpersonateAction`](crate::action::ImpersonateAction) in its rows or its record pages' headers,
/// whose run needs the panel's impersonation. The action runs on the users' records alone, so no other
/// resource can offer it, and it is found by its type, so a host's own action of its name passes.
fn impersonates<U: 'static>(resource: &dyn Resource<U>) -> bool {
    resource.identity().model() == std::any::TypeId::of::<U>() && resource.schema().offers_impersonation()
}

/// Whether anyone may download the files of the disk `name` from their URLs: a local disk marked
/// `public()`, a Laravel Cloud bucket with a public URL, or a read-through disk over one. An S3
/// bucket's policy, which the panel can't read, decides for its files.
fn is_public_disk(filesystems: &Filesystems, name: &str, depth: usize) -> bool {
    // A read-through disk that reads through itself, however far, would never end.
    if depth > filesystems.disks.len() {
        return false;
    }
    match filesystems.disks.get(name) {
        Some(DiskConfig::Local(disk)) => disk.public,
        Some(DiskConfig::LaravelCloud(disk)) => disk.public_url.is_some(),
        Some(DiskConfig::ReadThrough(disk)) => {
            is_public_disk(filesystems, &disk.primary, depth + 1)
                || is_public_disk(filesystems, &disk.fallback, depth + 1)
        }
        Some(DiskConfig::S3(_)) | None => false,
    }
}

/// The name of the type `T` without its path or its generic arguments, such as `PostResource`, and
/// `RedirectResource` for a plugin's `RedirectResource<User>`.
pub(crate) fn short_name<T: ?Sized>() -> &'static str {
    let name = std::any::type_name::<T>();
    let path = name.split('<').next().unwrap_or(name);
    path.rsplit("::").next().unwrap_or_default()
}

/// Adds the components of the host's custom fields, columns and entries in `value` to `found`, each
/// with its props.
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

/// Adds the registered colors that `value` names to `found`, as `custom:teal`: the values of its
/// `color` keys and the keys that end in `Color`, such as `trueColor`, where a schema holds a color,
/// and none of an icon's, which shares the prefix.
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
    use crate::Panel;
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
    fn the_panels_own_paths_hold_the_password_confirmation_pages() {
        let segment = crate::auth::confirmation::PATH.trim_start_matches('/');
        assert!(RESERVED_SLUGS.contains(&segment), "{segment}");
    }

    #[test]
    fn the_panels_own_paths_hold_the_content_security_policys_reports() {
        let segment = crate::csp::REPORTS_PATH.trim_start_matches('/');
        assert!(RESERVED_SLUGS.contains(&segment), "{segment}");
    }

    #[test]
    fn a_slug_of_the_panels_own_paths_or_its_login_pages_is_a_problem() {
        let checks = slugs(&[
            ("LoginResource", "login"),
            ("SignInPage", "sign-in"),
            ("UploadsPage", "uploads"),
        ]);
        assert_eq!(
            checks.slug_problems(&["sign-in"]),
            [
                "SignInPage's slug `sign-in` is one of the panel's own paths, whose routes would shadow it: give it \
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

    #[derive(Clone, Serialize)]
    struct User;

    impl Authenticatable for User {
        type Id = i64;

        fn auth_id(&self) -> i64 {
            1
        }

        fn auth_password(&self) -> Option<&laravel::hash::PasswordHash> {
            None
        }

        fn remember_token(&self) -> Option<&str> {
            None
        }
    }

    #[test]
    fn a_catalog_key_missing_from_a_locale_of_the_panel_fails_the_boot() {
        use std::sync::LazyLock;

        use crate::i18n::{Catalog, Messages};
        use crate::renderer::fixture::Fixture;

        #[derive(Clone, Copy)]
        enum Desk {
            Newsroom,
        }

        impl Catalog for Desk {
            const KEYS: &'static [Self] = &[Self::Newsroom];
            const LOCALES: &'static [(&'static str, &'static str)] =
                &[("en", r#"{ "newsroom": "Newsroom" }"#), ("vi", "{}")];

            fn key(self) -> &'static str {
                "newsroom"
            }

            fn messages() -> &'static Messages {
                static MESSAGES: LazyLock<Messages> = LazyLock::new(|| Messages::new(Desk::LOCALES));
                &MESSAGES
            }
        }

        let panel = || {
            Panel::new(crate::any_user::<User>)
                .renderer::<Fixture>()
                .catalog::<Desk>()
                .catalog::<Desk>()
        };
        assert!(panel().check().is_ok(), "the panel's one locale is `en`");
        assert_eq!(
            panel().translations("vi", "{}").check().unwrap_err().problems,
            ["the `Desk` catalog's `vi` messages lack `newsroom`"],
            "once, however often the catalog is registered"
        );
    }

    #[test]
    fn a_public_files_disk_fails_the_boot_without_its_opt_in() {
        use laravel::config::filesystems::{LocalDisk, ReadThroughDisk};

        let mut filesystems = Filesystems::default();
        let panel = || Panel::new(crate::any_user::<User>);
        assert!(
            panel().files_disk_problems(&filesystems).is_empty(),
            "`local` is private"
        );

        let problems = panel().files_disk("public").files_disk_problems(&filesystems);
        assert_eq!(problems.len(), 1);
        assert!(
            problems[0].starts_with("the panel's files disk is `public`, a public disk"),
            "{problems:?}"
        );
        assert!(
            panel()
                .files_disk("public")
                .allow_public_files_disk()
                .files_disk_problems(&filesystems)
                .is_empty()
        );

        filesystems.default = "public".into();
        assert_eq!(
            panel().files_disk_problems(&filesystems).len(),
            1,
            "the default disk is public"
        );

        filesystems.add_disk("mirror", ReadThroughDisk::new("documents", "public"));
        filesystems.add_disk("documents", LocalDisk::new("storage/app/documents"));
        let problems = panel().files_disk("mirror").files_disk_problems(&filesystems);
        assert_eq!(problems.len(), 1, "a read-through disk over a public one is public");

        let problems = panel().files_disk("archive").files_disk_problems(&filesystems);
        assert!(
            problems[0].contains("which the `filesystems` configuration doesn't have"),
            "{problems:?}"
        );

        filesystems.add_disk("loop", ReadThroughDisk::new("loop", "loop"));
        assert!(panel().files_disk("loop").files_disk_problems(&filesystems).is_empty());
    }

    #[test]
    fn the_global_search_waits_at_most_five_seconds_and_keeps_a_key_binding() {
        use std::time::Duration;

        let panel = || Panel::new(crate::any_user::<User>);
        assert!(
            panel()
                .global_search_debounce(Duration::from_secs(5))
                .checks
                .problems
                .is_empty()
        );
        assert_eq!(
            panel().global_search_debounce(Duration::from_secs(6)).checks.problems,
            ["the global search can't wait more than 5 seconds for the typing to stop"]
        );
        assert_eq!(
            panel().global_search_key_bindings([]).checks.problems,
            ["the global search needs a key binding that opens the palette"]
        );
        // A panel without a searchable resource shares no search, so that the palette searches nothing.
        assert!(panel().global_search_schema().is_none());
    }

    #[test]
    fn a_named_color_is_one_that_the_panel_registers() {
        let schema = serde_json::json!({
            "table": {
                "columns": [
                    { "name": "stage", "colors": [{ "value": "draft", "color": "custom:teal" }] },
                    { "name": "pinned", "trueColor": "custom:amber-2", "trueIcon": "custom:forge-anvil" },
                ],
                "recordActions": [{ "name": "publish", "color": "custom:teal", "icon": "custom:teal" }],
            },
            "form": { "components": [{ "component": "Text", "props": { "color": "custom:Plum" } }] },
        });
        let mut panel = Panel::new(crate::any_user::<User>).colors(crate::Colors::new().register("teal", "#0d9488"));
        panel.checks.custom_colors("PostResource", &schema);
        assert_eq!(
            panel.color_problems(),
            [
                "PostResource names the color `amber-2`, which the panel doesn't register: add it to the panel's \
                 colors, as `Colors::new().register(\"amber-2\", \"#0d9488\")`",
                "PostResource names the color `custom:Plum`, whose name isn't kebab-case: name it with \
                 `Color::custom(\"..\")`, such as `Color::custom(\"teal\")`",
            ]
        );
    }

    #[test]
    fn a_followed_channel_is_one_that_the_panel_can_listen_on() {
        let mut panel = Panel::new(crate::any_user::<User>);
        panel.checks.live_channels = vec![
            ("CommentResource".to_owned(), "comments.{tenant}"),
            ("OrderResource".to_owned(), "storefront.orders"),
        ];
        assert_eq!(
            panel.live_channel_problems(),
            [
                "CommentResource's list follows the channel `comments.{tenant}`, whose `{tenant}` a panel without \
              tenants has none of: drop it"
            ]
        );
    }

    #[test]
    fn the_exports_retention_is_a_fixed_and_positive_length() {
        use std::panic::{AssertUnwindSafe, catch_unwind};

        use laravel::time::ToSpan;

        let panel = || Panel::new(crate::any_user::<User>);
        assert_eq!(panel().exports_retention, 7 * 86_400, "a week unless set");
        assert_eq!(panel().exports_retention(36.hours()).exports_retention, 36 * 3600);
        assert_eq!(panel().exports_retention(2.days()).exports_retention, 2 * 86_400);
        for retention in [1.month(), 0.days(), (-1).days()] {
            let built = catch_unwind(AssertUnwindSafe(|| panel().exports_retention(retention)));
            assert!(built.is_err(), "{retention}");
        }
    }
}
