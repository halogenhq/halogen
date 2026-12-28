use serde_json::Value;

use super::TestPanel;
use crate::PanelUser;
use crate::ai::tools::Toolbox;
use crate::ai::{Grant, Scope};
use crate::schema::{Screen, ScreenView};
use crate::screens::{UNAVAILABLE, resolve, view};

/// A fault of a screen, at the path of what it names, such as `parts[1].date`.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct ScreenFault {
    /// The path.
    pub path: String,
    /// What the model reads of it.
    pub message: String,
}

/// A screen as its viewer sees it, or each fault that keeps it from them, as
/// [`TestPanel::resolve_screen`] resolves it.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct ScreenResolution {
    /// The screen as the viewer sees it. A part's `data_url` is its path, since no route answers
    /// a screen without a conversation.
    pub view: ScreenView,
    /// The faults that refuse it, in the parts' order.
    pub faults: Vec<ScreenFault>,
}

impl ScreenResolution {
    /// Asserts that the screen has no fault.
    ///
    /// # Panics
    ///
    /// When it has one.
    #[track_caller]
    pub fn assert_resolved(&self) -> &Self {
        assert!(self.faults.is_empty(), "the screen is refused with {:?}", self.faults);
        self
    }

    /// Asserts that the screen is refused with `message` at `path`.
    ///
    /// # Panics
    ///
    /// When it isn't.
    #[track_caller]
    pub fn assert_fault(&self, path: &str, message: &str) -> &Self {
        assert!(
            self.faults
                .iter()
                .any(|fault| fault.path == path && fault.message == message),
            "no fault `{message}` at `{path}` among {:?}",
            self.faults
        );
        self
    }
}

impl<U: PanelUser, T> TestPanel<'_, U, T> {
    /// Resolves `screen`, the input of the assistant's `show-screen`, as the tool does for `user` in
    /// the panel, under the tenant that [`tenant`](Self::tenant) names, with no conversation and no
    /// provider: the screen's rules, apart from a run.
    ///
    /// ```ignore
    /// app.halogen()
    ///     .tenant(&forge)
    ///     .resolve_screen(&contributor, json!({ "title": "Fees", "parts": [..] }))
    ///     .await
    ///     .assert_fault(
    ///         "parts[0].stats[0].column",
    ///         "These records have no column `fee` that you may read. The columns are `title`, `views`.",
    ///     );
    /// ```
    ///
    /// # Panics
    ///
    /// When `screen` isn't a screen, or the panel isn't registered.
    pub async fn resolve_screen(&self, user: &U, screen: Value) -> ScreenResolution {
        let screen: Screen =
            serde_json::from_value(screen).unwrap_or_else(|error| panic!("the screen isn't one: {error}"));
        let resolved = self
            .scope(async || {
                let panel = self.registered().await?;
                let grant = Grant::new(Scope::ALL);
                let toolbox = Toolbox {
                    panel: &panel,
                    user,
                    grant: &grant,
                    actions: &[],
                };
                let (parts, faults) = resolve(&toolbox, &screen).await?;
                let unavailable = panel.trans(UNAVAILABLE, &[]);
                let view = view(&screen, &parts, &faults, &unavailable, |index| {
                    format!("parts[{index}]")
                });
                let faults = faults
                    .iter()
                    .map(|(path, message)| ScreenFault {
                        path: path.to_owned(),
                        message: message.to_owned(),
                    })
                    .collect();
                Ok(ScreenResolution { view, faults })
            })
            .await;
        resolved.unwrap_or_else(|error| panic!("the screen doesn't resolve: {error}"))
    }
}
