use std::future::Future;

use crate::action::Input;

/// Where a schema page reads its data and writes it, such as the settings that the Settings plugin
/// keeps. `#[halogen::page(store = SiteSettingsStore)]` gives the page the store's
/// [`mount`](Self::mount), [`version`](Self::version) and [`save`](Self::save), and the page keeps its
/// own form, policy and actions.
///
/// Its functions are the page's hooks of the same names, so they run as
/// [`Page::mount`](crate::Page::mount), [`Page::version`](crate::Page::version) and
/// [`Page::submit`](crate::Page::submit) do: `version` again in the save's transaction, and `save`
/// with the data that the form validated, after which the page shows "Saved".
#[diagnostic::on_unimplemented(
    message = "`{Self}` isn't the store of a page's data for a `{U}`",
    label = "no `impl halogen::PageStore<{U}>` for this type",
    note = "implement `halogen::PageStore<{U}>` for `{Self}` with its `Data`, `mount` and `save`"
)]
pub trait PageStore<U>: Send + Sync + 'static {
    /// The page's data, which its form edits.
    type Data: Input + Sync;

    /// The data that the form starts from for `user`, or `None` for its fields' defaults.
    fn mount(user: &U) -> impl Future<Output = laravel::Result<Option<Self::Data>>> + Send;

    /// The version of what `mount` gives, read with its row locked, or `None` for a store that takes
    /// every save.
    fn version(user: &U) -> impl Future<Output = laravel::Result<Option<String>>> + Send {
        let _ = user;
        async { Ok(None) }
    }

    /// Writes the form's validated `data`.
    fn save(user: &U, data: Self::Data) -> impl Future<Output = laravel::Result<()>> + Send;
}
