use super::AssertableHalogenPage;
use crate::testing::WidgetData;
use crate::widgets::{self, Widget};

impl<R> AssertableHalogenPage<R> {
    /// Assert that the page shows the widget `W`: the dashboard's or a resource page's, which its
    /// `can_view` and its table's resource let the user see.
    #[track_caller]
    pub fn assert_widget_visible<W: Widget>(&self) -> &Self {
        let name = W::NAME;
        let shown = self.widget_names();
        self.check(shown.contains(&name), || {
            format!("expected the page to show the widget `{name}`, but it shows {shown:?}")
        })
    }

    /// Assert that the page hides the widget `W` from the user, who then receives nothing of it.
    #[track_caller]
    pub fn assert_widget_hidden<W: Widget>(&self) -> &Self {
        let name = W::NAME;
        let shown = self.widget_names();
        self.check(!shown.contains(&name), || {
            format!("expected the page to hide the widget `{name}`, but it shows it")
        });
        self.missing(&widgets::prop_name(name))
    }

    /// What the widget `W` shows on the page, typed by its content: a `StatsOverview` for a
    /// `StatsOverviewWidget`, a `Chart` for a `ChartWidget`, and a custom widget's own props. A
    /// widget's data loads right after the page, which this reloads it for, unless it is eager.
    ///
    /// # Panics
    ///
    /// When the page doesn't show the widget, or its data failed.
    #[track_caller]
    pub fn widget_data<W>(&self) -> impl Future<Output = <W::Content as WidgetData>::Data> + use<'_, R, W>
    where
        W: Widget,
        W::Content: WidgetData,
    {
        self.assert_widget_visible::<W>();
        let prop = widgets::prop_name(W::NAME);
        let reload = match self.page.prop(&prop) {
            Some(_) => None,
            None => Some(self.reload_only(&[&prop])),
        };
        async move {
            let reloaded = match reload {
                Some(reload) => Some(reload.await),
                None => None,
            };
            let page = reloaded.as_ref().unwrap_or(self);
            let data = page.expect(&prop).clone();
            // In debug mode the page says why, in place of the data.
            if let Some(error) = data.get("widgetError").and_then(serde_json::Value::as_str) {
                page.fail(format!(
                    "expected the data of the widget in `{prop}`, but it failed: {error}"
                ));
            }
            serde_json::from_value(data)
                .unwrap_or_else(|error| page.fail(format!("expected the data of the widget in `{prop}`: {error}")))
        }
    }
}
