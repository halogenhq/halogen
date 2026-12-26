use std::any::TypeId;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::fmt;
use std::sync::{LazyLock, PoisonError, RwLock};

use serde::Deserialize;
use serde_json::Value;
use serde_json::value::RawValue;

use crate::PanelUser;
use crate::panel::AnyPanel;
use crate::schema::names::is_kebab;
use crate::schema::{Icon, IconAlias, contract};

/// An icon set that a crate ships: the drawings of its icons, embedded in the crate, and the icon that it gives each
/// place where a panel shows an icon of its own, which a panel adds with
/// [`Panel::icon_set`](crate::Panel::icon_set):
///
/// ```ignore
/// pub struct Phosphor;
///
/// impl halogen::IconSet for Phosphor {
///     const ID: &'static str = "phosphor-icons";
///     const DRAWINGS: &'static str = include_str!("../icons.json");
///     const ICONS: &'static [(IconAlias, Icon)] = &[
///         (IconAlias::DashboardNavigationItem, Icon::custom("phosphor-icons-house")),
///         (IconAlias::TablesSearchField, Icon::custom("phosphor-icons-magnifying-glass")),
///     ];
/// }
/// ```
///
/// A response carries the drawing of each of the set's icons that it names, as it does lucide's, so that the page
/// draws them in its first paint and the application needs no Node. The drawings are the application's: any panel's
/// response draws a set's icon once a panel adds the set. A published set gives every place an icon of its own, which
/// [`assert_icon_set_conforms`](crate::testing::assert_icon_set_conforms) checks.
#[diagnostic::on_unimplemented(
    message = "`{Self}` isn't an icon set",
    label = "no `impl halogen::IconSet` for this type",
    note = "implement `halogen::IconSet` for `{Self}` with its `ID` and `DRAWINGS`"
)]
pub trait IconSet: 'static {
    /// The set's ID, in kebab-case, such as `phosphor-icons`: the crate's name without `halogen-`. Every name that the
    /// set draws starts with it and a hyphen, `phosphor-icons-house`.
    const ID: &'static str;

    /// The drawings, which `include_str!` embeds: a JSON object from a name to its SVG elements on a grid of 24 by 24,
    /// in the format of lucide-static's `icon-nodes.json`. An element is one of SVG's basic shapes with its geometry
    /// and paint attributes, which the contract's `IconElement` lists, over lucide's defaults: no fill, a stroke of
    /// the text's color 2 wide, round caps and joins.
    const DRAWINGS: &'static str;

    /// The icon that the set gives each place where a panel shows an icon of its own, `Icon::custom` with a name that
    /// it draws. A panel's own [`icons`](crate::Panel::icons) win over them.
    const ICONS: &'static [(IconAlias, Icon)];
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct AddedSet {
    type_id: TypeId,
    pub(crate) id: &'static str,
    name: &'static str,
    drawings: &'static str,
    pub(crate) icons: &'static [(IconAlias, Icon)],
}

impl AddedSet {
    pub(crate) fn of<S: IconSet>() -> Self {
        Self {
            type_id: TypeId::of::<S>(),
            id: S::ID,
            name: crate::boot::short_name::<S>(),
            drawings: S::DRAWINGS,
            icons: S::ICONS,
        }
    }

    pub(crate) fn is(&self, other: &AddedSet) -> bool {
        self.type_id == other.type_id
    }
}

/// A rule of the set's that it breaks.
#[derive(Debug)]
pub(crate) enum Problem {
    Id(String),
    Drawings(serde_json::Error),
    Name(String),
    Drawing(String, String),
    Undrawn(IconAlias, &'static str),
}

impl fmt::Display for Problem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Id(id) => write!(
                f,
                "its ID `{id}` isn't kebab-case and its own, such as `phosphor-icons`: name it after its crate without \
                 `halogen-`"
            ),
            Self::Drawings(error) => write!(f, "its drawings aren't a JSON object of drawings by name: {error}"),
            Self::Name(name) => write!(
                f,
                "it draws `{name}`, a name that isn't kebab-case or doesn't start with its ID and a hyphen"
            ),
            Self::Drawing(name, problem) => write!(f, "its drawing of `{name}` {problem}"),
            Self::Undrawn(alias, icon) => write!(
                f,
                "it gives `IconAlias::{alias:?}` the icon `custom:{icon}`, which it doesn't draw: draw it, or give the \
                 place an icon that it draws"
            ),
        }
    }
}

/// The set's drawings by name, with the rules that it breaks.
pub(crate) fn read<'a>(
    id: &str,
    drawings: &'a str,
    icons: &[(IconAlias, Icon)],
) -> (BTreeMap<String, &'a RawValue>, Vec<Problem>) {
    let mut problems = Vec::new();
    if !is_kebab(id) || id == "halogen" || id.starts_with("halogen-") {
        problems.push(Problem::Id(id.to_owned()));
    }
    let drawn: BTreeMap<String, &RawValue> = match serde_json::from_str(drawings) {
        Ok(drawn) => drawn,
        Err(error) => {
            problems.push(Problem::Drawings(error));
            return (BTreeMap::new(), problems);
        }
    };
    let prefix = format!("{id}-");
    for (name, drawing) in &drawn {
        if !is_kebab(name) || name.strip_prefix(&prefix).is_none_or(str::is_empty) {
            problems.push(Problem::Name(name.clone()));
        }
        if let Some(problem) = drawing_problem(drawing.get()) {
            problems.push(Problem::Drawing(name.clone(), problem));
        }
    }
    for (alias, icon) in icons {
        if icon.is_custom() && !drawn.contains_key(icon.name()) {
            problems.push(Problem::Undrawn(*alias, icon.name()));
        }
    }
    (drawn, problems)
}

// The shapes and their attributes that the contract's `IconElement` allows.
struct Elements {
    tags: HashSet<String>,
    attributes: HashSet<String>,
}

static ELEMENTS: LazyLock<Elements> = LazyLock::new(|| {
    #[derive(Deserialize)]
    struct Schema {
        #[serde(rename = "$defs")]
        defs: Defs,
    }
    #[derive(Deserialize)]
    struct Defs {
        #[serde(rename = "IconElement")]
        element: Element,
    }
    #[derive(Deserialize)]
    struct Element {
        #[serde(rename = "prefixItems")]
        items: (Tags, Attributes),
    }
    #[derive(Deserialize)]
    struct Tags {
        #[serde(rename = "enum")]
        tags: HashSet<String>,
    }
    #[derive(Deserialize)]
    struct Attributes {
        #[serde(rename = "propertyNames")]
        names: Tags,
    }
    let schema: Schema =
        serde_json::from_str(contract::file("icons.schema.json")).expect("the contract describes an icon's elements");
    let (tags, attributes) = schema.defs.element.items;
    Elements {
        tags: tags.tags,
        attributes: attributes.names.tags,
    }
});

fn drawing_problem(drawing: &str) -> Option<String> {
    let Ok(Value::Array(elements)) = serde_json::from_str(drawing) else {
        return Some("isn't a list of elements".to_owned());
    };
    if elements.is_empty() {
        return Some("has no element".to_owned());
    }
    for element in &elements {
        let Some([Value::String(tag), Value::Object(attributes)]) = element.as_array().map(Vec::as_slice) else {
            return Some("has an element that isn't a tag and its attributes".to_owned());
        };
        if !ELEMENTS.tags.contains(tag) {
            return Some(format!("has a `{tag}`, which isn't one of SVG's basic shapes"));
        }
        for (attribute, value) in attributes {
            if !ELEMENTS.attributes.contains(attribute) {
                return Some(format!(
                    "gives a `{tag}` the attribute `{attribute}`, which isn't one of a shape's geometry and paint"
                ));
            }
            if !value.is_string() {
                return Some(format!("gives a `{tag}`'s `{attribute}` a value that isn't text"));
            }
        }
    }
    None
}

// The drawings of the sets that the application's panels add, by name without `custom:`. A set's names start with its
// ID, so sets don't overlap, and a set that another panel or application adds again changes nothing.
#[derive(Default)]
struct Registry {
    sets: HashMap<&'static str, &'static str>,
    names: HashMap<&'static str, Vec<String>>,
    drawn: HashMap<String, &'static RawValue>,
}

static REGISTRY: LazyLock<RwLock<Registry>> = LazyLock::new(RwLock::default);

/// The drawing of the custom icon `name`, without `custom:`, of a set that a panel added.
pub(crate) fn drawing(name: &str) -> Option<&'static RawValue> {
    REGISTRY
        .read()
        .unwrap_or_else(PoisonError::into_inner)
        .drawn
        .get(name)
        .copied()
}

/// The names that the set `id` draws, in order, without `custom:`.
pub(crate) fn names(id: &str) -> Vec<String> {
    let registry = REGISTRY.read().unwrap_or_else(PoisonError::into_inner);
    registry.names.get(id).cloned().unwrap_or_default()
}

fn register(set: &AddedSet, drawn: BTreeMap<String, &'static RawValue>) -> Option<String> {
    let mut registry = REGISTRY.write().unwrap_or_else(PoisonError::into_inner);
    match registry.sets.get(set.id) {
        Some(drawings) if *drawings == set.drawings => return None,
        Some(_) => {
            return Some(format!(
                "another icon set has the ID `{}`, with other drawings: give each set an ID of its own",
                set.id
            ));
        }
        None => {}
    }
    if let Some(name) = drawn.keys().find(|name| registry.drawn.contains_key(*name)) {
        return Some(format!(
            "another icon set draws `{name}`, since its ID starts as `{}` does: give each set an ID that no other's \
             starts with",
            set.id
        ));
    }
    registry.sets.insert(set.id, set.drawings);
    registry.names.insert(set.id, drawn.keys().cloned().collect());
    registry.drawn.extend(drawn);
    None
}

/// What keeps the panel's icon sets from drawing. The drawings of each set that keeps the rules join the application's.
pub(crate) fn problems<U: PanelUser>(panel: &AnyPanel<U>) -> Vec<String> {
    let mut problems = Vec::new();
    for set in &panel.branding.icon_sets {
        let (drawn, own) = read(set.id, set.drawings, set.icons);
        let own: Vec<String> = if own.is_empty() {
            register(set, drawn).into_iter().collect()
        } else {
            own.iter().map(ToString::to_string).collect()
        };
        problems.extend(
            own.into_iter()
                .map(|problem| format!("the icon set `{}`: {problem}", set.name)),
        );
    }
    problems
}

/// The places of the contract's `IconAlias` that `icons` gives none of the custom icons that `drawn` holds.
pub(crate) fn uncovered(icons: &[(IconAlias, Icon)], drawn: &BTreeMap<String, &RawValue>) -> Vec<IconAlias> {
    #[derive(Deserialize)]
    struct Schema {
        #[serde(rename = "$defs")]
        defs: Defs,
    }
    #[derive(Deserialize)]
    struct Defs {
        #[serde(rename = "IconAlias")]
        alias: Aliases,
    }
    #[derive(Deserialize)]
    struct Aliases {
        #[serde(rename = "oneOf")]
        aliases: Vec<Alias>,
    }
    #[derive(Deserialize)]
    struct Alias {
        #[serde(rename = "const")]
        alias: IconAlias,
    }
    let schema: Schema =
        serde_json::from_str(contract::file("icons.schema.json")).expect("the contract lists the icon aliases");
    let given: BTreeMap<IconAlias, Icon> = icons.iter().copied().collect();
    schema
        .defs
        .alias
        .aliases
        .into_iter()
        .map(|alias| alias.alias)
        .filter(|alias| {
            !given
                .get(alias)
                .is_some_and(|icon| icon.is_custom() && drawn.contains_key(icon.name()))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use serde_json::json;

    use super::*;

    #[derive(Deserialize)]
    struct Vectors {
        cases: Vec<Case>,
    }

    #[derive(Deserialize)]
    struct Case {
        description: String,
        id: String,
        drawings: Value,
        icons: BTreeMap<IconAlias, Icon>,
        problems: BTreeSet<String>,
        covers: bool,
    }

    fn code(problem: &Problem) -> &'static str {
        match problem {
            Problem::Id(_) => "id",
            Problem::Drawings(_) => "drawings",
            Problem::Name(_) => "name",
            Problem::Drawing(..) => "drawing",
            Problem::Undrawn(..) => "undrawn",
        }
    }

    #[test]
    fn a_set_keeps_the_rules_of_the_vectors() {
        let vectors: Vectors = serde_json::from_str(include_str!("../../../conformance/vectors/icon-sets.json"))
            .expect("the vectors parse");
        for case in vectors.cases {
            let drawings = case.drawings.to_string();
            let icons: Vec<(IconAlias, Icon)> = case.icons.into_iter().collect();
            let (drawn, problems) = read(&case.id, &drawings, &icons);
            let rules: BTreeSet<String> = problems.iter().map(|problem| code(problem).to_owned()).collect();
            assert_eq!(rules, case.problems, "{}: {problems:?}", case.description);
            assert_eq!(
                uncovered(&icons, &drawn).is_empty(),
                case.covers,
                "{}",
                case.description
            );
        }
    }

    #[test]
    fn every_lucide_drawing_keeps_the_rules() {
        let lucide: BTreeMap<String, &RawValue> =
            serde_json::from_str(include_str!("../resources/icon-nodes.json")).expect("lucide's drawings parse");
        let broken: Vec<(&String, String)> = lucide
            .iter()
            .filter_map(|(name, drawing)| Some((name, drawing_problem(drawing.get())?)))
            .collect();
        assert!(broken.is_empty(), "{broken:?}");
    }

    #[test]
    fn a_set_registers_once_and_its_id_stays_its_own() {
        static DRAWINGS: &str = r#"{"registry-icons-mark": [["circle", {"cx": "12", "cy": "12", "r": "8"}]]}"#;
        static OTHER: &str = r#"{"registry-icons-mark": [["rect", {"width": "24", "height": "24"}]]}"#;
        static OVERLAPPING: &str = r#"{"registry-icons-mark": [["path", {"d": "M3 3h18"}]]}"#;
        let set = |id, drawings| AddedSet {
            type_id: TypeId::of::<()>(),
            id,
            name: "Fixture",
            drawings,
            icons: &[],
        };
        let added = |id, drawings| {
            let set = set(id, drawings);
            register(&set, read(set.id, set.drawings, set.icons).0)
        };

        assert_eq!(added("registry-icons", DRAWINGS), None);
        assert_eq!(
            added("registry-icons", DRAWINGS),
            None,
            "a set added again changes nothing"
        );
        assert_eq!(
            serde_json::to_value(drawing("registry-icons-mark")).unwrap(),
            json!([["circle", { "cx": "12", "cy": "12", "r": "8" }]])
        );
        assert!(added("registry-icons", OTHER).is_some_and(|problem| problem.contains("an ID of its own")));
        assert!(
            added("registry", OVERLAPPING).is_some_and(|problem| problem.contains("draws `registry-icons-mark`")),
            "an ID that starts another's draws one of the other's names"
        );
        assert!(drawing("registry-icons-missing").is_none());
    }
}
