//! What the targets share: the parts of each kind of scene that both implementations compare, read
//! from a sample's builders or from the page that Shop's seeded app answers, and the
//! harness that compares each with its frozen scene, `conformance/previews/<region>.json`,
//! or writes its parts there under `HALOGEN_WRITE_SCENES`.

// Each target uses the kinds of scene that its pages show.
#![allow(dead_code)]

use std::collections::BTreeSet;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use app::models::{Order, OrderStatus, User};
use app::policies::AdminPolicy;
use halogen::action::{Actions, BulkActions};
use halogen::form::Form;
use halogen::macro_support::{FormSpec, TableSpec};
use halogen::table::Table;
use halogen::testing::prelude::*;
use halogen::widgets::{ChartWidget, Stat, StatsOverviewWidget};
use halogen::{ModelResource, Notification, Panel, Resource, schema};
use halogen_react::React;
use laravel::testing::prelude::*;
use libtest_mimic::{Arguments, Trial};
use serde::Serialize;
use serde_json::ser::{PrettyFormatter, Serializer};
use serde_json::{Map, Value, json};

/// What a scene's test compares with the frozen scene, by its key there.
pub type Parts = Map<String, Value>;

type PageRequest = Box<dyn FnOnce(&Value) -> Result<Parts, String> + Send>;

/// A previewed sample's parts: what its builders give, or a page of Shop's app, which the
/// test requests as the frozen scene's page and record say.
pub enum Scene {
    Built(Parts),
    Page(PageRequest),
}

fn built<const N: usize>(parts: [(&str, Value); N]) -> Scene {
    Scene::Built(
        parts
            .into_iter()
            .map(|(key, value)| (key.to_owned(), value))
            .collect(),
    )
}

/// A form's or a layout's sample: its form.
pub fn form_scene<M: 'static>(form: Form<M>) -> Scene {
    built([("form", serde_json::to_value(form.to_schema()).unwrap())])
}

/// A form's sample with a field that decides something for each request, as
/// `disabled_options_with` does: its form as a request of no panel user sees it.
pub fn seen_form_scene<M: 'static>(form: Form<M>) -> Scene {
    let form = FormSpec::from(form);
    let access = runtime()
        .block_on(form.access(&()))
        .expect("the form's access");
    built([(
        "form",
        serde_json::to_value(form.to_schema_for(&access)).unwrap(),
    )])
}

/// `scene`, a list's, with the columns of its `table` as a request of no panel user sees them.
pub fn seen_list_scene<M: 'static>(scene: Scene, table: Table<M>) -> Scene {
    let Scene::Built(mut parts) = scene else {
        panic!("a list's scene is its builders'");
    };
    let table = runtime()
        .block_on(TableSpec::from(table).for_user(Some(&())))
        .expect("the table's access");
    parts["table"]["columns"] = serde_json::to_value(table.to_schema().columns).unwrap();
    Scene::Built(parts)
}

fn runtime() -> tokio::runtime::Runtime {
    tokio::runtime::Builder::new_current_thread()
        .build()
        .expect("a runtime")
}

/// A list's sample: the resource's table.
pub fn list_scene<R>() -> Scene
where
    R: ModelResource + Resource<User> + Default,
{
    let table = R::default().schema().declared().table;
    built([("table", serde_json::to_value(table).unwrap())])
}

/// An infolist's sample: the resource's infolist.
pub fn infolist_scene<R>() -> Scene
where
    R: ModelResource + Resource<User> + Default,
{
    let infolist = R::default().schema().declared().infolist;
    built([("infolist", serde_json::to_value(infolist).unwrap())])
}

/// An action's sample: the record actions that place it.
pub fn action_scene<R>(actions: Actions<R>) -> Scene
where
    R: ModelResource + Resource<User> + Default,
{
    built([(
        "actions",
        serde_json::to_value(actions.to_schema()).unwrap(),
    )])
}

/// An action's sample that a list draws: the actions of its rows.
pub fn row_scene<R>(actions: Actions<R>) -> Scene
where
    R: ModelResource + Resource<User> + Default,
{
    built([(
        "recordActions",
        serde_json::to_value(actions.to_schema()).unwrap(),
    )])
}

/// A bulk action's sample: the actions of its list's toolbar.
pub fn bulk_scene<R>(actions: BulkActions<R>) -> Scene
where
    R: ModelResource + Resource<User> + Default,
{
    built([(
        "toolbarActions",
        serde_json::to_value(actions.to_schema()).unwrap(),
    )])
}

/// What a widget's sample gives: a stats overview, a lone stat or a stat array, which a
/// stats overview holds, or a chart.
pub trait Content {
    fn data(self) -> Value;
}

impl Content for StatsOverviewWidget {
    fn data(self) -> Value {
        serde_json::to_value(self).unwrap()
    }
}

impl Content for ChartWidget {
    fn data(self) -> Value {
        serde_json::to_value(self).unwrap()
    }
}

impl Content for Stat {
    fn data(self) -> Value {
        StatsOverviewWidget::new([self]).data()
    }
}

impl<const N: usize> Content for [Stat; N] {
    fn data(self) -> Value {
        StatsOverviewWidget::new(self).data()
    }
}

impl<T: Content> Content for laravel::Result<T> {
    fn data(self) -> Value {
        self.unwrap().data()
    }
}

/// A widget's sample: its content, under the name that the scene shows it by.
pub fn widget_scene(content: impl Content) -> Scene {
    built([("data", json!({ "preview": content.data() }))])
}

/// A notification's sample: the toast that it flashes.
pub fn notification_scene(notification: Notification) -> Scene {
    built([("toasts", json!([schema::Notification::from(notification)]))])
}

/// A resource page's sample: the `resource` and `headerActions` props of the page that
/// Shop's app answers an admin with, the scene's `resourcePage` of the scene's `record`, in
/// a panel that registers the resource alone.
pub fn resource_page_scene<R>() -> Scene
where
    R: ModelResource + Resource<User> + Default + 'static,
{
    page_scene::<R>(|panel| panel)
}

/// A resource page's sample whose resource relates to `C`'s model, in a panel that registers
/// `C` beside it, as the panel needs for each relationship.
pub fn resource_page_scene_beside<R, C>() -> Scene
where
    R: ModelResource + Resource<User> + Default + 'static,
    C: Resource<User> + Default + 'static,
{
    page_scene::<R>(|panel| panel.resource::<C>())
}

fn page_scene<R>(register: fn(Panel<User>) -> Panel<User>) -> Scene
where
    R: ModelResource + Resource<User> + Default + 'static,
{
    Scene::Page(Box::new(move |scene: &Value| {
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .map_err(|error| error.to_string())?;
        runtime.block_on(async {
            let panel = register(
                Panel::new(AdminPolicy::view_panel)
                    .renderer::<React>()
                    .resource::<R>(),
            );
            let app = app::testing::create_with(panel);
            app.scope(async || page_parts::<R>(&app, scene).await).await
        })
    }))
}

async fn page_parts<R>(app: &Application, scene: &Value) -> Result<Parts, String>
where
    R: ModelResource + Resource<User> + Default,
{
    let admin = User::factory()
        .create()
        .await
        .map_err(|error| error.to_string())?;
    let key_name = scene["resource"]["recordRouteKeyName"]
        .as_str()
        .unwrap_or("id");
    let key = match &scene["record"][key_name] {
        Value::String(key) => key.clone(),
        key => key.to_string(),
    };
    // The seed gives an order the status of its age, which the actions on it depend on.
    if let (Some(number), Ok(status)) = (
        scene["record"]["number"].as_str(),
        serde_json::from_value::<OrderStatus>(scene["record"]["status"].clone()),
    ) {
        let order = Order::query()
            .filter(Order::number.eq(number))
            .first()
            .await;
        if let Some(mut order) = order.map_err(|error| error.to_string())? {
            order
                .update()
                .status(status)
                .await
                .map_err(|error| error.to_string())?;
        }
    }
    let request = match scene["resourcePage"].as_str() {
        Some("index") => app.halogen::<User>().index::<R>(),
        Some("create") => app.halogen::<User>().create::<R>(),
        Some("edit") => app.halogen::<User>().edit::<R>(key),
        Some("view") => app.halogen::<User>().show::<R>(key),
        page => {
            return Err(format!(
                "the scene's page {page:?} is no page of a resource's"
            ));
        }
    };
    let page = request.acting_as(&admin).await.assert_halogen();
    let mut parts: Parts = ["resource", "headerActions"]
        .into_iter()
        .map(|prop| {
            (
                prop.to_owned(),
                page.prop(prop).cloned().unwrap_or(Value::Null),
            )
        })
        .collect();
    // The scene names its icons, and the previews' frame loads their drawings.
    if let Some(Value::Object(resource)) = parts.get_mut("resource") {
        resource.remove("iconNodes");
    }
    Ok(parts)
}

/// Where a part sits in a frozen scene: a list's table in its resource, the actions of its
/// rows and its toolbar in that table, every other part under its own key.
fn pointer(part: &str) -> String {
    match part {
        "table" => "/resource/table".to_owned(),
        "recordActions" | "toolbarActions" => format!("/resource/table/{part}"),
        part => format!("/{part}"),
    }
}

/// The JSON pointer of the first place where `actual` differs from `expected`.
fn difference(expected: &Value, actual: &Value, path: &str) -> Option<String> {
    match (expected, actual) {
        (Value::Object(expected), Value::Object(actual)) => expected
            .keys()
            .chain(actual.keys())
            .collect::<BTreeSet<_>>()
            .into_iter()
            .find_map(|key| {
                let path = format!("{path}/{key}");
                match (expected.get(key), actual.get(key)) {
                    (Some(expected), Some(actual)) => difference(expected, actual, &path),
                    _ => Some(path),
                }
            }),
        (Value::Array(expected), Value::Array(actual))
            if expected.len() == actual.len() =>
        {
            expected.iter().zip(actual).enumerate().find_map(
                |(index, (expected, actual))| {
                    difference(expected, actual, &format!("{path}/{index}"))
                },
            )
        }
        _ => (expected != actual).then(|| path.to_owned()),
    }
}

/// The first part of `parts` that differs from the frozen `scene`, named by its pointer.
fn compare(region: &str, scene: &Value, parts: &Parts) -> Result<(), String> {
    for (part, actual) in parts {
        let at = pointer(part);
        let Some(expected) = scene.pointer(&at) else {
            return Err(format!("{region}'s scene holds no {part} at {at}"));
        };
        if let Some(path) = difference(expected, actual, &at) {
            let relative = &path[at.len()..];
            return Err(format!(
                "{region} differs from its scene at {path}: the scene holds {}, the sample gives {}; \
                 if the sample is right, HALOGEN_WRITE_SCENES=1 writes its parts into the scene",
                expected
                    .pointer(relative)
                    .map_or("nothing".into(), Value::to_string),
                actual
                    .pointer(relative)
                    .map_or("nothing".into(), Value::to_string),
            ));
        }
    }
    Ok(())
}

/// Whether the samples' parts go into their scenes. CI compares, whatever the variable says.
fn writes() -> bool {
    env::var_os("HALOGEN_WRITE_SCENES").is_some() && env::var_os("CI").is_none()
}

/// Puts `parts` into the `scene` at `path`, whose record, options and states stay.
fn write(path: &Path, mut scene: Value, parts: &Parts) -> Result<(), String> {
    let before = scene.clone();
    for (part, actual) in parts {
        let at = pointer(part);
        let frozen = scene
            .pointer_mut(&at)
            .ok_or_else(|| format!("{} holds no {part} at {at}", path.display()))?;
        *frozen = in_order(frozen, actual);
    }
    if scene == before {
        return Ok(());
    }
    let mut text = Vec::new();
    let mut json =
        Serializer::with_formatter(&mut text, PrettyFormatter::with_indent(b"    "));
    scene
        .serialize(&mut json)
        .map_err(|error| error.to_string())?;
    text.push(b'\n');
    fs::write(path, text).map_err(|error| error.to_string())
}

/// `actual` with its keys in the order of `frozen`, so that a diff shows the change alone.
fn in_order(frozen: &Value, actual: &Value) -> Value {
    match (frozen, actual) {
        (Value::Object(frozen), Value::Object(actual)) => {
            let kept = frozen.iter().filter_map(|(key, old)| {
                Some((key.clone(), in_order(old, actual.get(key)?)))
            });
            let added = actual
                .iter()
                .filter(|(key, _)| !frozen.contains_key(*key))
                .map(|(key, value)| (key.clone(), value.clone()));
            Value::Object(kept.chain(added).collect())
        }
        (Value::Array(frozen), Value::Array(actual)) => actual
            .iter()
            .enumerate()
            .map(|(index, value)| {
                frozen
                    .get(index)
                    .map_or_else(|| value.clone(), |old| in_order(old, value))
            })
            .collect(),
        _ => actual.clone(),
    }
}

/// The regions that the pages include with a `preview`, which the site draws by name.
fn previewed() -> BTreeSet<String> {
    let docs = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../../../docs");
    let mut pages = Vec::new();
    files(&docs, &mut pages);
    let mut found = BTreeSet::new();
    for page in pages
        .into_iter()
        .filter(|page| page.extension().is_some_and(|extension| extension == "md"))
    {
        for line in fs::read_to_string(&page).unwrap().lines() {
            if let Some((specifier, attributes)) = line
                .trim_start()
                .strip_prefix("::include[")
                .and_then(|rest| rest.split_once(']'))
                && attributes.contains("preview=")
                && let Some((_, region)) = specifier.rsplit_once('#')
            {
                found.insert(region.to_owned());
            }
        }
    }
    found
}

/// The frozen scenes, `conformance/previews`.
fn directory() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../../../conformance/previews")
}

fn files(directory: &Path, found: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(directory).into_iter().flatten() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            files(&path, found);
        } else {
            found.push(path);
        }
    }
}

/// Every frozen scene of the regions that `owns` picks, by region.
fn frozen(owns: &impl Fn(&str) -> bool) -> BTreeSet<String> {
    let directory = directory();
    let mut found = Vec::new();
    files(&directory, &mut found);
    found
        .into_iter()
        .filter(|file| {
            file.extension()
                .is_some_and(|extension| extension == "json")
        })
        .map(|file| {
            file.strip_prefix(&directory)
                .unwrap()
                .with_extension("")
                .to_string_lossy()
                .replace('\\', "/")
        })
        .filter(|region| owns(region))
        .collect()
}

fn test(region: &str, scene: Scene) -> Result<(), String> {
    let path = directory().join(format!("{region}.json"));
    let frozen: Value = fs::read_to_string(&path)
        .ok()
        .and_then(|text| serde_json::from_str(&text).ok())
        .ok_or_else(|| format!("{} isn't a frozen scene", path.display()))?;
    let parts = match scene {
        Scene::Built(parts) => parts,
        Scene::Page(request) => request(&frozen)?,
    };
    if writes() {
        return write(&path, frozen, &parts);
    }
    compare(region, &frozen, &parts)
}

/// Compares each region's sample with its frozen scene, or writes it, as a test of its own, and checks
/// that `scenes` maps every region of `owns` that a page previews and that has a frozen
/// scene, and no other; returns the exit code that the target's `main` returns.
pub fn run(
    owns: impl Fn(&str) -> bool + Send + 'static,
    scenes: Vec<(&'static str, Scene)>,
) -> ExitCode {
    let mapped: BTreeSet<String> =
        scenes.iter().map(|(name, _)| (*name).to_owned()).collect();
    let mut trials: Vec<Trial> = scenes
        .into_iter()
        .map(|(region, scene)| {
            Trial::test(region, move || test(region, scene).map_err(Into::into))
        })
        .collect();
    trials.push(Trial::test("every previewed region has its frozen scene", move || {
        let previewed: BTreeSet<String> =
            previewed().into_iter().filter(|region| owns(region)).collect();
        let unmapped: Vec<&String> = previewed.symmetric_difference(&mapped).collect();
        let frozen = frozen(&owns);
        let unfrozen: Vec<&String> = previewed.symmetric_difference(&frozen).collect();
        match (unmapped.is_empty(), unfrozen.is_empty()) {
            (true, true) => Ok(()),
            _ => Err(format!(
                "`scenes` maps each region that a page includes with a `preview` to the builder \
                 that it shows, and conformance/previews freezes its scene: unmapped {unmapped:?}, \
                 without a frozen scene or never previewed {unfrozen:?}"
            )
            .into()),
        }
    }));
    libtest_mimic::run(&Arguments::from_args(), trials).exit_code()
}
