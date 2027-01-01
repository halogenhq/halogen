use std::any::TypeId;
use std::collections::HashMap;
use std::sync::{Arc, PoisonError, RwLock};

use halogen::PanelUser;
use halogen::i18n::Label;

use crate::stored::{Scope, is_locale};

/// What a panel's plugin says of its texts.
#[derive(Debug)]
pub(crate) struct Settings {
    /// Each language's tag and name, in the list's order.
    pub(crate) locales: Vec<(String, Label)>,
    pub(crate) tenant_texts: bool,
}

impl Settings {
    /// The language's tag as the plugin names it, and its name.
    pub(crate) fn locale(&self, tag: &str) -> Option<&(String, Label)> {
        self.locales.iter().find(|(declared, _)| is_locale(declared, tag))
    }

    /// Whose texts the panel writes.
    pub(crate) fn scope(&self) -> laravel::Result<Scope> {
        if self.tenant_texts {
            Scope::current_tenant()
        } else {
            Ok(Scope::application())
        }
    }

    /// Whose texts the panel's emails read, the nearest first.
    pub(crate) fn scopes(&self) -> laravel::Result<Vec<Scope>> {
        let mut scopes = vec![self.scope()?];
        if self.tenant_texts {
            scopes.push(Scope::application());
        }
        Ok(scopes)
    }
}

/// The settings of each panel that has the plugin, by its users' type and its name, which `boot` fills.
#[derive(Clone, Default)]
pub(crate) struct Panels(Arc<RwLock<Registered>>);

type Registered = HashMap<(TypeId, &'static str), Arc<Settings>>;

impl Panels {
    pub(crate) fn insert<U: PanelUser>(&self, panel: &'static str, settings: Settings) {
        self.0
            .write()
            .unwrap_or_else(PoisonError::into_inner)
            .insert((TypeId::of::<U>(), panel), Arc::new(settings));
    }
}

/// The settings of the request's panel.
pub(crate) async fn settings<U: PanelUser>() -> laravel::Result<Arc<Settings>> {
    let panel = halogen::panel::<U>().await?;
    let panels = laravel::resolve::<Panels>().await?;
    let found = panels
        .0
        .read()
        .unwrap_or_else(PoisonError::into_inner)
        .get(&(TypeId::of::<U>(), panel.id()))
        .cloned();
    found.ok_or_else(|| {
        laravel::Error::msg(format!(
            "the panel `{}` lacks the Email texts plugin, whose resource it lists",
            panel.id()
        ))
    })
}
