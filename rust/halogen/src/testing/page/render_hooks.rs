use serde::Deserialize;
use serde_json::Value;

use super::AssertableHalogenPage;
use crate::schema::RenderHook;
use crate::testing::custom_props::{validator, violations};

impl<R> AssertableHalogenPage<R> {
    /// Takes the props of the page's render hook whose component is `component`, which `props_with`
    /// computes in each request, from the page or from the reload that the browser sends, asserts that they are what `schema` describes, the
    /// component's `<name>.schema.json`, and gives them back for the test's own assertions. A hook
    /// whose props are set once has them checked at boot by
    /// [`assert_custom_props`](crate::testing::assert_custom_props). It needs the `contract-checks`
    /// feature.
    ///
    /// ```ignore
    /// let page = app.get("/admin").acting_as(&editor).await.assert_halogen();
    /// let props = page
    ///     .assert_render_hook_props(
    ///         "BrokenLinksNotice",
    ///         include_str!("../resources/js/halogen/broken-links-notice.schema.json"),
    ///     )
    ///     .await;
    /// assert_eq!(props["count"], 1);
    /// ```
    ///
    /// # Panics
    ///
    /// When the page renders no hook of `component`, when the hook's props are set once, when
    /// `schema` isn't a JSON Schema, and with each error of the props by its JSON pointer and rule.
    #[track_caller]
    pub fn assert_render_hook_props(
        &self,
        component: &str,
        schema: &str,
    ) -> impl Future<Output = Value> + Send + use<R> {
        let hooks = self.page.prop("panel.renderHooks").and_then(Value::as_array);
        let Some(hook) = hooks.into_iter().flatten().find(|hook| hook["component"] == component) else {
            let rendered: Vec<&Value> = hooks.into_iter().flatten().map(|hook| &hook["component"]).collect();
            self.fail(format!(
                "expected the page to render the hook component `{component}`, but it renders {rendered:?}"
            ))
        };
        let Some(key) = hook["propsKey"].as_str().map(str::to_owned) else {
            self.fail(format!(
                "the props of `{component}` are set once, so `assert_custom_props` checks them as the panel boots"
            ))
        };
        let owner = format!("render hook `{}`", hook["hook"].as_str().unwrap_or_default());
        let component = component.to_owned();
        let schema = schema.to_owned();
        let is_with_page = RenderHook::deserialize(&hook["hook"]).is_ok_and(RenderHook::is_above_content);
        let prop = if is_with_page {
            "pageHookProps"
        } else {
            "renderHookProps"
        };
        let reload = self.reload_only(&[prop]);
        async move {
            let page = reload.await;
            let props = page.expect(&format!("{prop}.{key}")).clone();
            let validator = validator(&component, &schema);
            let problems: Vec<String> = violations(&validator, &owner, &props).collect();
            if !problems.is_empty() {
                page.fail(format!(
                    "the props of `{component}` aren't what its schema describes:\n{}",
                    problems.join("\n")
                ));
            }
            props
        }
    }
}
