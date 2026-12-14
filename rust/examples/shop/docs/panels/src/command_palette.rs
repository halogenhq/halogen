//! The samples of docs/rust/panels/command-palette.md.

pub mod configure_search {
    //#region panels/command-palette/1
    use std::time::Duration;

    use halogen::{Key, KeyBinding, Panel};
    use halogen_react::React;

    use crate::models::User;
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            .global_search_key_bindings([
                KeyBinding::primary(Key::K),
                KeyBinding::new(Key::Slash),
            ])
            .global_search_debounce(Duration::from_millis(300))
    }
    //#endregion panels/command-palette/1
}
