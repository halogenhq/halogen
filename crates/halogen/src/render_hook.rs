//! Render hooks: the places of the panel's layout where a component of an asset module renders, such
//! as a notice at the end of the sidebar's navigation or a link below the login form.

#[cfg(feature = "custom-components")]
use laravel::auth::Authenticatable;
#[cfg(feature = "custom-components")]
use serde::Serialize;
#[cfg(feature = "custom-components")]
use ts_rs::TS;

#[cfg(feature = "custom-components")]
use crate::Panel;
use crate::schema;
pub use crate::schema::RenderHook;

/// A component of an asset module that renders in a [`RenderHook`], by the name that the module
/// registers it under with `registerHalogenComponent`. The component receives `Props` as `props`:
///
/// ```ignore
/// #[derive(Serialize, halogen::TS)]
/// #[ts(crate = "halogen::ts_rs", export, export_to = "../resources/js/halogen/redirects-notice.gen.ts")]
/// pub struct RedirectsNoticeProps {
///     pub status: u16,
/// }
///
/// pub struct RedirectsNotice;
///
/// impl HookComponent for RedirectsNotice {
///     const COMPONENT: &'static str = "RedirectsNotice";
///     type Props = RedirectsNoticeProps;
/// }
///
/// panel.render_hook::<RedirectsNotice>(RenderHook::SidebarNavEnd, RedirectsNoticeProps { status: 301 })
/// ```
#[cfg(feature = "custom-components")]
pub trait HookComponent: 'static {
    /// The name that the asset module registers the component under.
    const COMPONENT: &'static str;

    /// What the component receives as `props`.
    type Props: Serialize + TS;
}

#[cfg(feature = "custom-components")]
impl<U: Authenticatable + Serialize> Panel<U> {
    /// Renders the component `C` with `props` in `hook`, after the components that the hook already
    /// renders. Every page of the layout renders it, for every user that the hook shows to: the hooks
    /// of the document and of the login form show to guests too, so their props are public.
    ///
    /// The panel fails to boot when `C`'s `COMPONENT` is empty or `props` doesn't serialize to JSON,
    /// and, for a plugin's hook, when none of the plugin's asset modules lists the component.
    pub fn render_hook<C: HookComponent>(mut self, hook: RenderHook, props: C::Props) -> Self {
        let owner = format!("render hook `{}`", hook_name(hook));
        if C::COMPONENT.trim().is_empty() {
            self.checks.problem(format!(
                "the {owner}'s `COMPONENT` is empty: give it the name that the asset module registers"
            ));
        }
        let props = serde_json::to_value(props).unwrap_or_else(|error| {
            self.checks
                .problem(format!("the {owner}'s props don't serialize to JSON: {error}"));
            serde_json::Value::Null
        });
        self.checks.component(owner, C::COMPONENT);
        self.render_hooks.push(schema::RenderHookComponent {
            hook,
            component: C::COMPONENT.into(),
            props,
        });
        self
    }
}

/// The components of `hooks` that render for the user, or, for a guest, those of the document and
/// the login form, which the pages that guests see render.
pub(crate) fn visible(hooks: &[schema::RenderHookComponent], is_member: bool) -> Vec<schema::RenderHookComponent> {
    hooks
        .iter()
        .filter(|item| {
            is_member
                || matches!(
                    item.hook,
                    RenderHook::HeadEnd
                        | RenderHook::BodyEnd
                        | RenderHook::LoginFormBefore
                        | RenderHook::LoginFormAfter
                )
        })
        .cloned()
        .collect()
}

/// The hook's name on the wire, such as `sidebarNavEnd`.
#[cfg(feature = "custom-components")]
fn hook_name(hook: RenderHook) -> String {
    serde_json::to_value(hook)
        .ok()
        .and_then(|name| name.as_str().map(str::to_owned))
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn item(hook: RenderHook) -> schema::RenderHookComponent {
        schema::RenderHookComponent {
            hook,
            component: "Notice".into(),
            props: json!(null),
        }
    }

    #[test]
    fn guests_get_only_the_hooks_of_the_document_and_the_login_form() {
        let hooks = [
            item(RenderHook::HeadEnd),
            item(RenderHook::SidebarNavEnd),
            item(RenderHook::LoginFormAfter),
            item(RenderHook::ContentBefore),
        ];
        let hooks_of = |is_member| {
            visible(&hooks, is_member)
                .into_iter()
                .map(|item| item.hook)
                .collect::<Vec<_>>()
        };
        assert_eq!(hooks_of(false), [RenderHook::HeadEnd, RenderHook::LoginFormAfter]);
        assert_eq!(hooks_of(true).len(), 4);
    }

    #[test]
    #[cfg(feature = "custom-components")]
    fn a_hook_is_named_as_on_the_wire() {
        assert_eq!(hook_name(RenderHook::SidebarNavEnd), "sidebarNavEnd");
    }
}
