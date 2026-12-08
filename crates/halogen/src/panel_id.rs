//! Panels as types: each panel of an application has an ID type, which names it in the container, in
//! its handlers and in the URLs into it.

use std::any::{TypeId, type_name};

/// The type that names a panel, as Filament's `id('write')` does with a string: its container
/// binding, its handlers' instantiations and the URLs into it are the panel's own, so that two
/// panels of one user type route apart, and a URL into a panel that doesn't exist fails to compile.
///
/// ```ignore
/// pub struct Write;
///
/// impl halogen::PanelId for Write {
///     const ID: &'static str = "write";
/// }
///
/// Panel::new(PortalPolicy::view_portal).id::<Write>().path("/write")
/// ```
pub trait PanelId: Send + Sync + 'static {
    /// The panel's ID, unique among the application's panels of one user type, such as `write`.
    const ID: &'static str;
}

/// The ID of the panel that [`Panel::new`](crate::Panel::new) makes, `admin`, until
/// [`id`](crate::Panel::id) names another.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct Admin;

impl PanelId for Admin {
    const ID: &'static str = "admin";
}

/// A panel's ID type as a value, which a context compares with [`is`](Self::is).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct PanelKey {
    type_id: TypeId,
    pub(crate) id: &'static str,
    /// The ID type's path, which names the panel in the request's context.
    pub(crate) name: &'static str,
}

impl PanelKey {
    pub(crate) fn of<P: PanelId>() -> Self {
        Self {
            type_id: TypeId::of::<P>(),
            id: P::ID,
            name: type_name::<P>(),
        }
    }

    /// Whether the key is the panel `P`'s.
    pub(crate) fn is<P: PanelId>(&self) -> bool {
        self.type_id == TypeId::of::<P>()
    }
}

/// Whether the panel `P` serves the current request, or served the request that dispatched the
/// current job, as in `halogen::is_panel::<Write>()`: so that a definition shared by several panels,
/// such as an action's handler, a page's `mount` or a resource's `query`, differs by panel without
/// naming it by a string. Outside a panel's request, no panel is current.
pub fn is_panel<P: PanelId>() -> bool {
    laravel::context::Context::current()
        .and_then(|_| laravel::context::get_hidden::<String>(crate::panel::CURRENT))
        .is_some_and(|current| current == type_name::<P>())
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Write;

    impl PanelId for Write {
        const ID: &'static str = "write";
    }

    #[test]
    fn a_key_is_its_own_panels() {
        let key = PanelKey::of::<Write>();
        assert!(key.is::<Write>());
        assert!(!key.is::<Admin>());
        assert_eq!(key.id, "write");
    }
}
