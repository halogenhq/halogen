//! Icon sets: a panel gives each place where it shows an icon of its own the icons of its sets in their order, under
//! its own `icons`, and a response that names a set's icon carries its drawing, as it does lucide's. A set that breaks
//! a set's rules, or that takes another set's ID, fails the boot.

use halogen::testing::prelude::*;
use halogen::{Icon, IconAlias, IconSet, NavigationItem, Panel, any_user};
use laravel::testing::prelude::*;
use serde_json::json;

pub mod support;

use support::renderer::Fixture;
use support::{EDITOR, User, boot_report};

struct Workshop;

impl IconSet for Workshop {
    const ID: &'static str = "workshop-icons";
    const DRAWINGS: &'static str = r#"{
        "workshop-icons-anvil": [["path", {"d": "M4 9h16l-4 6H8z", "fill": "currentColor", "stroke": "none"}]],
        "workshop-icons-hammer": [["path", {"d": "m15 12-8.5 8.5a2.12 2.12 0 0 1-3-3L12 9"}]],
        "workshop-icons-tongs": [["line", {"x1": "4", "y1": "20", "x2": "20", "y2": "4", "stroke-width": "1.5"}]]
    }"#;
    const ICONS: &'static [(IconAlias, Icon)] = &[
        (IconAlias::DashboardNavigationItem, Icon::custom("workshop-icons-anvil")),
        (IconAlias::EditAction, Icon::custom("workshop-icons-hammer")),
        (IconAlias::TablesSearchField, Icon::custom("workshop-icons-tongs")),
    ];
}

/// A set added after Workshop, which gives the edit action an icon of its own.
struct Quills;

impl IconSet for Quills {
    const ID: &'static str = "quill-icons";
    const DRAWINGS: &'static str = r#"{"quill-icons-pen": [["path", {"d": "M12 20h9M16.5 3.5l4 4L7 21H3v-4z"}]]}"#;
    const ICONS: &'static [(IconAlias, Icon)] = &[(IconAlias::EditAction, Icon::custom("quill-icons-pen"))];
}

/// A set whose name, drawing and icon break the rules.
struct Broken;

impl IconSet for Broken {
    const ID: &'static str = "broken-icons";
    const DRAWINGS: &'static str = r#"{
        "house": [["path", {"d": "M3 10 12 3l9 7v11H3z"}]],
        "broken-icons-alert": [["script", {"d": "alert(1)"}]]
    }"#;
    const ICONS: &'static [(IconAlias, Icon)] = &[(IconAlias::DeleteAction, Icon::custom("broken-icons-trash"))];
}

/// Two sets of one ID with other drawings.
struct First;

impl IconSet for First {
    const ID: &'static str = "twin-icons";
    const DRAWINGS: &'static str = r#"{"twin-icons-mark": [["circle", {"cx": "12", "cy": "12", "r": "8"}]]}"#;
    const ICONS: &'static [(IconAlias, Icon)] = &[];
}

struct Second;

impl IconSet for Second {
    const ID: &'static str = "twin-icons";
    const DRAWINGS: &'static str = r#"{"twin-icons-mark": [["rect", {"width": "16", "height": "16"}]]}"#;
    const ICONS: &'static [(IconAlias, Icon)] = &[];
}

/// Workshop, added twice, then Quills, under the panel's own search icon, and a link that wears a set's icon.
fn create() -> Application {
    support::create(
        Panel::new(any_user::<User>)
            .renderer::<Fixture>()
            .icon_set::<Workshop>()
            .icons([(IconAlias::TablesSearchField, Icon::TextSearch)])
            .icon_set::<Quills>()
            .icon_set::<Workshop>()
            .navigation_item(
                NavigationItem::new("Tools")
                    .url("https://example.com/tools")
                    .icon(Icon::custom("workshop-icons-hammer")),
            ),
    )
}

#[laravel::test(app = create)]
async fn the_panel_layers_its_sets_under_its_own_icons_and_draws_them(app: Application) {
    let page = app.get("/admin").acting_as(&EDITOR).await.assert_ok().assert_halogen();
    page.equals(
        "panel.icons",
        json!({
            "dashboardNavigationItem": "custom:workshop-icons-anvil",
            "editAction": "custom:quill-icons-pen",
            "tablesSearchField": "text-search",
        }),
    )
    .equals(
        "panel.iconNodes.custom:workshop-icons-anvil",
        json!([["path", { "d": "M4 9h16l-4 6H8z", "fill": "currentColor", "stroke": "none" }]]),
    )
    .equals(
        "panel.iconNodes.custom:quill-icons-pen",
        json!([["path", { "d": "M12 20h9M16.5 3.5l4 4L7 21H3v-4z" }]]),
    )
    .has("panel.iconNodes.text-search")
    .missing("panel.iconNodes.custom:workshop-icons-tongs");
}

#[laravel::test(app = create)]
async fn a_response_that_names_a_sets_icon_carries_its_drawing(app: Application) {
    app.get("/admin")
        .acting_as(&EDITOR)
        .await
        .assert_ok()
        .assert_halogen()
        .equals("panel.navigation.0.items.0.icon", "custom:workshop-icons-hammer")
        .equals(
            "panel.navigation.0.iconNodes.custom:workshop-icons-hammer",
            json!([["path", { "d": "m15 12-8.5 8.5a2.12 2.12 0 0 1-3-3L12 9" }]]),
        );
}

#[test]
fn a_set_that_breaks_the_rules_fails_the_boot() {
    let report = boot_report(&Panel::new(any_user::<User>).renderer::<Fixture>().icon_set::<Broken>());
    for problem in [
        "- the icon set `Broken`: it draws `house`, a name that isn't kebab-case or doesn't start with its ID and a \
         hyphen",
        "- the icon set `Broken`: its drawing of `broken-icons-alert` has a `script`, which isn't one of SVG's basic \
         shapes",
        "- the icon set `Broken`: it gives `IconAlias::DeleteAction` the icon `custom:broken-icons-trash`, which it \
         doesn't draw",
    ] {
        assert!(report.contains(problem), "{problem}\n{report}");
    }
}

#[test]
fn two_sets_of_one_id_fail_the_boot() {
    let report = boot_report(
        &Panel::new(any_user::<User>)
            .renderer::<Fixture>()
            .icon_set::<First>()
            .icon_set::<Second>(),
    );
    assert!(
        report.contains(
            "- the icon set `Second`: another icon set has the ID `twin-icons`, with other drawings: give each set an \
             ID of its own"
        ),
        "{report}"
    );
    assert!(!report.contains("the icon set `First`"), "{report}");
}
