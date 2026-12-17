use std::collections::{BTreeMap, HashMap};
use std::sync::LazyLock;

use laravel::inertia::{self, Prop};
use serde::Serialize;
use serde_json::Value;
use serde_json::value::RawValue;

use crate::icon_set;
use crate::schema::{Icon, IconNodes, RecordActionState};

// Lucide's published drawings, `lucide-static`'s `icon-nodes.json`, of which a response parses the ones it sends.
static DRAWINGS: LazyLock<HashMap<&'static str, &'static RawValue>> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../resources/icon-nodes.json")).expect("lucide's drawings are a JSON object")
});

/// The drawings of the icons that `value` names, lucide's and those of the application's icon sets, by the contract's
/// naming rule: an icon is a property named `icon` or `..Icon`, or a value of a map named `icons`.
pub(crate) fn of(value: &impl Serialize) -> IconNodes {
    let mut nodes = IconNodes::new();
    if let Ok(value) = serde_json::to_value(value) {
        collect(&value, &mut nodes);
    }
    nodes
}

pub(crate) fn of_icons(icons: impl IntoIterator<Item = Icon>) -> IconNodes {
    let mut nodes = IconNodes::new();
    for icon in icons {
        if icon.is_custom() {
            add(&format!("{CUSTOM}{}", icon.name()), &mut nodes);
        } else {
            add(icon.name(), &mut nodes);
        }
    }
    nodes
}

pub(crate) fn of_names<'a>(names: impl IntoIterator<Item = &'a str>) -> IconNodes {
    let mut nodes = IconNodes::new();
    for name in names {
        add(name, &mut nodes);
    }
    nodes
}

pub(crate) fn of_action_states(records: &BTreeMap<String, BTreeMap<String, RecordActionState>>) -> IconNodes {
    of_icons(
        records
            .values()
            .flat_map(BTreeMap::values)
            .filter_map(|state| state.icon),
    )
}

/// A page's `iconNodes`: `nodes`, and those that `named` reads once the page sends the prop.
pub(crate) fn prop(
    mut nodes: IconNodes,
    named: impl Future<Output = laravel::Result<IconNodes>> + Send + 'static,
) -> Prop {
    inertia::lazy(async move || {
        nodes.extend(named.await?);
        Ok::<_, laravel::Error>(nodes)
    })
}

fn collect(value: &Value, nodes: &mut IconNodes) {
    match value {
        Value::Array(values) => values.iter().for_each(|value| collect(value, nodes)),
        Value::Object(properties) => {
            for (name, value) in properties {
                match value {
                    Value::String(icon) if name == "icon" || name.ends_with("Icon") => add(icon, nodes),
                    Value::Object(icons) if name == "icons" => {
                        icons
                            .values()
                            .filter_map(Value::as_str)
                            .for_each(|icon| add(icon, nodes));
                    }
                    _ => collect(value, nodes),
                }
            }
        }
        _ => {}
    }
}

const CUSTOM: &str = "custom:";

fn add(name: &str, nodes: &mut IconNodes) {
    if nodes.contains_key(name) {
        return;
    }
    let drawing = match name.strip_prefix(CUSTOM) {
        Some(custom) => icon_set::drawing(custom),
        None => DRAWINGS.get(name).copied(),
    };
    if let Some(drawing) = drawing.and_then(|drawing| serde_json::from_str(drawing.get()).ok()) {
        nodes.insert(name.to_owned(), drawing);
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn names(nodes: &IconNodes) -> Vec<&str> {
        nodes.keys().map(String::as_str).collect()
    }

    #[test]
    fn every_icon_of_the_contract_has_a_drawing() {
        let contract: Value =
            serde_json::from_str(include_str!("../../../contract/v1/icons.schema.json")).expect("the contract is JSON");
        let icons = contract["$defs"]["LucideIcon"]["enum"]
            .as_array()
            .expect("the contract lists lucide's icons");
        let undrawn: Vec<&Value> = icons
            .iter()
            .filter(|icon| icon.as_str().is_none_or(|icon| !DRAWINGS.contains_key(icon)))
            .collect();
        assert!(
            undrawn.is_empty(),
            "`npm run copies` writes lucide's drawings: {undrawn:?}"
        );
    }

    #[test]
    fn a_drawing_is_lucides_elements_in_order() {
        assert_eq!(
            serde_json::to_value(of_icons([Icon::ChevronDown])).unwrap(),
            json!({ "chevron-down": [["path", { "d": "m6 9 6 6 6-6" }]] })
        );
    }

    #[test]
    fn finds_each_property_that_names_an_icon_once() {
        let nodes = of(&json!({
            "icon": "users",
            "table": { "emptyStateIcon": "inbox", "columns": [{ "icons": [{ "value": 1, "icon": "check" }] }] },
            "actions": [{ "icon": "users" }, { "modalIcon": "trash" }],
            "icons": { "draft": "pencil" },
            "label": "star",
            "iconColor": "danger",
        }));
        assert_eq!(names(&nodes), ["check", "inbox", "pencil", "trash", "users"]);
    }

    #[test]
    fn leaves_out_an_icon_that_the_host_registers() {
        let nodes = of(&json!({ "icon": Icon::custom("forge-anvil"), "activeIcon": "no-such-icon" }));
        assert!(nodes.is_empty());
        assert!(of_icons([Icon::custom("forge-anvil")]).is_empty());
    }

    struct Marks;

    impl crate::IconSet for Marks {
        const ID: &'static str = "nodes-marks";
        const DRAWINGS: &'static str = r#"{"nodes-marks-anvil": [["path", {"d": "M4 9h16l-4 6H8z"}]]}"#;
        const ICONS: &'static [(crate::schema::IconAlias, Icon)] = &[];
    }

    #[test]
    fn draws_an_icon_of_a_set_that_a_panel_added() {
        type User = crate::testing::FixtureUser;
        let panel = crate::Panel::new(crate::any_user::<User>).icon_set::<Marks>();
        assert!(crate::icon_set::problems::<User>(&panel).is_empty());
        let nodes = of(&json!({ "icon": Icon::custom("nodes-marks-anvil"), "actions": [{ "icon": "check" }] }));
        assert_eq!(
            serde_json::to_value(&nodes).unwrap(),
            json!({
                "check": [["path", { "d": "M20 6 9 17l-5-5" }]],
                "custom:nodes-marks-anvil": [["path", { "d": "M4 9h16l-4 6H8z" }]],
            })
        );
        assert_eq!(of_icons([Icon::custom("nodes-marks-anvil")]).len(), 1);
    }
}
