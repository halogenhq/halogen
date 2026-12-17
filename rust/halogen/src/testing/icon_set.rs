use crate::IconSet;
use crate::icon_set::{read, uncovered};

/// Asserts that the icon set `S` keeps the rules of a set, which a panel's boot checks too: its ID is kebab-case and
/// its own, every name that it draws is kebab-case under its ID, each drawing is a list of SVG's basic shapes with
/// their geometry and paint attributes, and each custom icon of its [`ICONS`](IconSet::ICONS) is one that it draws.
/// It also gives every place of this Halogen's contract where a panel shows an icon of its own, each `IconAlias`, a
/// custom icon that it draws, which a published set does and the plugin directory checks.
///
/// ```ignore
/// #[test]
/// fn the_icon_set_conforms() {
///     halogen::testing::assert_icon_set_conforms::<halogen_phosphor_icons::Phosphor>();
/// }
/// ```
///
/// # Panics
///
/// With every rule that the set breaks and every place that it leaves to the renderer's own icon.
#[track_caller]
pub fn assert_icon_set_conforms<S: IconSet>() {
    let (drawn, problems) = read(S::ID, S::DRAWINGS, S::ICONS);
    let mut problems: Vec<String> = problems.iter().map(ToString::to_string).collect();
    problems.extend(uncovered(S::ICONS, &drawn).into_iter().map(|alias| {
        format!("it gives `IconAlias::{alias:?}` no icon that it draws, so the place keeps the renderer's own")
    }));
    assert!(
        problems.is_empty(),
        "the icon set `{}` doesn't conform:\n- {}",
        S::ID,
        problems.join("\n- ")
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::schema::{Icon, IconAlias};

    struct Complete;

    impl IconSet for Complete {
        const ID: &'static str = "complete-icons";
        const DRAWINGS: &'static str =
            r#"{"complete-icons-square": [["rect", {"width": "16", "height": "16", "x": "4", "y": "4"}]]}"#;
        const ICONS: &'static [(IconAlias, Icon)] = &[
            (IconAlias::DashboardNavigationItem, SQUARE),
            (IconAlias::SidebarGroupCollapseButton, SQUARE),
            (IconAlias::TopbarOpenDatabaseNotificationsButton, SQUARE),
            (IconAlias::ThemeSwitcherLightButton, SQUARE),
            (IconAlias::ThemeSwitcherDarkButton, SQUARE),
            (IconAlias::ThemeSwitcherSystemButton, SQUARE),
            (IconAlias::UserMenuLogoutButton, SQUARE),
            (IconAlias::TablesSearchField, SQUARE),
            (IconAlias::TablesFiltersTriggerButton, SQUARE),
            (IconAlias::CreateAction, SQUARE),
            (IconAlias::ViewAction, SQUARE),
            (IconAlias::EditAction, SQUARE),
            (IconAlias::DeleteAction, SQUARE),
            (IconAlias::AttachAction, SQUARE),
            (IconAlias::DetachAction, SQUARE),
            (IconAlias::AssociateAction, SQUARE),
            (IconAlias::DissociateAction, SQUARE),
            (IconAlias::ExportAction, SQUARE),
            (IconAlias::ImportAction, SQUARE),
            (IconAlias::RestoreAction, SQUARE),
            (IconAlias::ForceDeleteAction, SQUARE),
        ];
    }

    const SQUARE: Icon = Icon::custom("complete-icons-square");

    struct Partial;

    impl IconSet for Partial {
        const ID: &'static str = "partial-icons";
        const DRAWINGS: &'static str = r#"{"partial-icons-square": [["rect", {"width": "16", "height": "16"}]]}"#;
        const ICONS: &'static [(IconAlias, Icon)] = &[
            (IconAlias::DashboardNavigationItem, Icon::custom("partial-icons-square")),
            (IconAlias::EditAction, Icon::Pencil),
            (IconAlias::DeleteAction, Icon::custom("partial-icons-trash")),
        ];
    }

    #[test]
    fn a_set_that_draws_every_place_conforms() {
        assert_icon_set_conforms::<Complete>();
    }

    #[test]
    fn a_set_names_what_it_leaves_out() {
        let failure = std::panic::catch_unwind(assert_icon_set_conforms::<Partial>).unwrap_err();
        let message = failure.downcast_ref::<String>().expect("the assertion's message");
        for line in [
            "the icon set `partial-icons` doesn't conform:",
            "- it gives `IconAlias::DeleteAction` the icon `custom:partial-icons-trash`, which it doesn't draw",
            "- it gives `IconAlias::EditAction` no icon that it draws, so the place keeps the renderer's own",
            "- it gives `IconAlias::ForceDeleteAction` no icon that it draws",
        ] {
            assert!(message.contains(line), "{line}\n{message}");
        }
        assert!(!message.contains("DashboardNavigationItem"), "{message}");
    }
}
