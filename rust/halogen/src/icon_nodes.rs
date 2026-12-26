use std::collections::{BTreeMap, HashMap};
use std::sync::LazyLock;

use laravel::inertia::{self, Prop};
use serde::Serialize;
use serde_json::value::RawValue;
use serde_json::{Map, Value};

use crate::icon_set;
use crate::schema::{Icon, IconNodes, IconOptions, RecordActionState};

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

/// The icon that `value` names, or those of a list's items.
pub(crate) fn names_in(value: &Value) -> impl Iterator<Item = &str> {
    let items = value.as_array().map_or(std::slice::from_ref(value), Vec::as_slice);
    items.iter().filter_map(Value::as_str)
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

/// The icons that a response names and draws nowhere, though lucide or an icon set has their drawings.
pub(crate) fn undrawn(response: &Value) -> Vec<String> {
    let mut nodes = of(response);
    drop_carried(response, &mut nodes);
    nodes.into_keys().collect()
}

fn drop_carried(value: &Value, nodes: &mut IconNodes) {
    let drop = |drawings: &Value, nodes: &mut IconNodes| {
        for name in drawings.as_object().into_iter().flat_map(Map::keys) {
            nodes.remove(name);
        }
    };
    match value {
        Value::Array(values) => values.iter().for_each(|value| drop_carried(value, nodes)),
        Value::Object(properties) => {
            for (name, value) in properties {
                match (name.as_str(), value) {
                    ("iconNodes" | "recordIconNodes", _) => drop(value, nodes),
                    ("optionLabels", Value::Object(labels)) => labels.values().for_each(|label| drop(label, nodes)),
                    _ => drop_carried(value, nodes),
                }
            }
        }
        _ => {}
    }
}

// How many icons a page of an icon picker's search holds.
const PER_PAGE: usize = 120;

static LUCIDE: LazyLock<Vec<Icon>> = LazyLock::new(|| {
    let mut names: Vec<&str> = DRAWINGS.keys().copied().collect();
    names.sort_unstable();
    names.into_iter().filter_map(icon_named).collect()
});

fn icon_named(name: &str) -> Option<Icon> {
    serde_json::from_value(Value::from(name)).ok()
}

pub(crate) fn is_drawn(name: &str) -> bool {
    match name.strip_prefix(CUSTOM) {
        Some(custom) => icon_set::drawing(custom).is_some(),
        None => DRAWINGS.contains_key(name),
    }
}

/// The icons that a panel of `sets` offers to pick: the sets' in their order, then lucide's.
pub(crate) fn offered(sets: impl IntoIterator<Item = &'static str>) -> Vec<Icon> {
    let mut offered: Vec<Icon> = sets
        .into_iter()
        .flat_map(icon_set::names)
        .filter_map(|name| icon_named(&format!("{CUSTOM}{name}")))
        .collect();
    offered.extend(LUCIDE.iter());
    offered
}

/// The page, from 1, of what `search` finds among `offered`, with the icons' drawings.
pub(crate) fn options(offered: Vec<Icon>, search: &str, page: u64) -> IconOptions {
    let found = find(offered, search);
    let skipped = usize::try_from(page.max(1) - 1)
        .unwrap_or(usize::MAX)
        .saturating_mul(PER_PAGE);
    let icons: Vec<Icon> = found.iter().skip(skipped).take(PER_PAGE).copied().collect();
    IconOptions {
        icon_nodes: of_icons(icons.iter().copied()),
        total: found.len(),
        icons,
    }
}

// The order that contract/README.md gives a search, "Find an icon".
fn find(offered: Vec<Icon>, search: &str) -> Vec<Icon> {
    let search = search.to_lowercase();
    let words: Vec<&str> = search.split(['-', ' ']).filter(|word| !word.is_empty()).collect();
    if words.is_empty() {
        return offered;
    }
    let whole = words.join("-");
    let mut ranked: Vec<(u8, Icon)> = offered
        .into_iter()
        .filter(|icon| words.iter().all(|word| icon.name().contains(word)))
        .map(|icon| {
            let name = icon.name();
            let rank = if name == whole {
                0
            } else if name.starts_with(&whole) {
                1
            } else if words
                .iter()
                .all(|word| format!("-{name}").contains(&format!("-{word}")))
            {
                2
            } else {
                3
            };
            (rank, icon)
        })
        .collect();
    ranked.sort_by_key(|(rank, _)| *rank);
    ranked.into_iter().map(|(_, icon)| icon).collect()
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
    fn an_answer_draws_the_icons_that_it_names() {
        let drawn = json!([["path", { "d": "M0 0" }]]);
        let answer = json!({
            "table": { "resource": { "icon": "users", "iconNodes": { "users": drawn } }, "recordIconNodes": { "pin": drawn } },
            "cells": [{ "icon": "pin" }, { "icon": "scan-eye" }],
            "optionLabels": { "icon": { "mic": drawn }, "author": "Mia" },
            "record": { "icon": "mic", "nextIcon": "a word" },
            "icons": { "draft": "pencil" },
        });
        assert_eq!(undrawn(&answer), ["pencil", "scan-eye"]);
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

    #[test]
    fn a_search_finds_the_icons_of_the_shared_cases_in_order() {
        #[derive(serde::Deserialize)]
        struct Cases {
            icons: Vec<Icon>,
            cases: Vec<Case>,
        }
        #[derive(serde::Deserialize)]
        struct Case {
            description: String,
            search: String,
            finds: Vec<Icon>,
        }
        let Cases { icons, cases } =
            serde_json::from_str(include_str!("../../../conformance/vectors/icon-search.json")).unwrap();
        for case in cases {
            assert_eq!(find(icons.clone(), &case.search), case.finds, "{}", case.description);
        }
    }

    #[test]
    fn the_options_come_a_page_at_a_time_with_their_drawings() {
        let first = options(offered([]), "", 1);
        assert_eq!((first.icons.len(), first.icon_nodes.len()), (PER_PAGE, PER_PAGE));
        assert_eq!(first.total, LUCIDE.len());
        let past = options(offered([]), "", u64::MAX);
        assert!(past.icons.is_empty());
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
