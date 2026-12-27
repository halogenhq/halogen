use laravel::prelude::*;
use laravel::validation::{InvalidInput, Rule, Rules};
use serde::Deserialize;
use serde_json::Value;

use crate::dashboard::{self, Dashboard};
use crate::dashboard_layouts::{PlacedWidget, kept};
use crate::form::Wording;
use crate::panel::AnyPanel;
use crate::schema::ColumnSpan;
use crate::{Panel, PanelId, PanelUser};

const MOST_WIDGETS: usize = 200;

#[laravel::input]
#[validate(authenticated, rules = Self::rules)]
pub(crate) struct UpdateDashboardLayout {
    widgets: Vec<ShownWidget>,
    hidden: Vec<String>,
}

#[laravel::input]
#[serde(rename_all = "camelCase")]
pub(crate) struct ShownWidget {
    name: String,
    column_span: Option<Value>,
}

impl UpdateDashboardLayout {
    async fn rules(&self, _: &Request, rules: Rules) -> laravel::Result<Rules> {
        let words = Wording::current().await;
        let most = || words.rule("validation.max.array", Rule::max_items(MOST_WIDGETS));
        Ok(rules.field("widgets", [most()]).field("hidden", [most()]))
    }
}

pub(crate) async fn update<D: Dashboard, I: PanelId>(
    panel: Inject<Panel<D::User, I>>,
    Authenticated(user): Authenticated<D::User>,
    Valid(input): Valid<UpdateDashboardLayout>,
) -> laravel::Result<Redirect> {
    let dashboard = dashboard::find::<D>(&panel)?;
    dashboard::authorize::<D>(&user).await?.authorize()?;
    let store = panel
        .features
        .dashboard_layouts
        .as_deref()
        .ok_or_else(|| laravel::abort(404))?;
    let sent = placed(&panel, input)?;
    let denied = dashboard.denied_widgets(&panel, &user).await?;
    let scope = panel.user_rows_scope();
    let stored = store.layout(&user, &scope, dashboard.path()).await?.unwrap_or_default();
    let widgets = kept(&dashboard.declared_layout(&panel), &denied, &stored, &sent);
    store.put(&user, &scope, dashboard.path(), widgets).await?;
    Ok(Redirect::back())
}

pub(crate) async fn destroy<D: Dashboard, I: PanelId>(
    panel: Inject<Panel<D::User, I>>,
    Authenticated(user): Authenticated<D::User>,
) -> laravel::Result<Redirect> {
    let dashboard = dashboard::find::<D>(&panel)?;
    dashboard::authorize::<D>(&user).await?.authorize()?;
    let store = panel
        .features
        .dashboard_layouts
        .as_deref()
        .ok_or_else(|| laravel::abort(404))?;
    store.delete(&user, &panel.user_rows_scope(), dashboard.path()).await?;
    Ok(Redirect::back())
}

fn placed<U: PanelUser>(panel: &AnyPanel<U>, input: UpdateDashboardLayout) -> laravel::Result<Vec<PlacedWidget>> {
    let refused = |field: String, key: &str| {
        let message = panel.trans(key, &[("attribute", &field)]);
        laravel::Error::from(InvalidInput::new().with(field, message))
    };
    let mut placed: Vec<PlacedWidget> = Vec::with_capacity(input.widgets.len() + input.hidden.len());
    let is_placed = |placed: &[PlacedWidget], name: &str| placed.iter().any(|widget| widget.name == name);
    for (index, widget) in input.widgets.into_iter().enumerate() {
        if widget.name.trim().is_empty() {
            return Err(refused(format!("widgets.{index}.name"), "validation.required"));
        }
        if is_placed(&placed, &widget.name) {
            return Err(refused(format!("widgets.{index}.name"), "validation.distinct"));
        }
        let column_span = match widget.column_span {
            None | Some(Value::Null) => None,
            Some(span) => Some(
                ColumnSpan::deserialize(&span)
                    .map_err(|_| refused(format!("widgets.{index}.columnSpan"), "validation.in"))?,
            ),
        };
        placed.push(PlacedWidget {
            column_span,
            ..PlacedWidget::new(widget.name)
        });
    }
    for (index, name) in input.hidden.into_iter().enumerate() {
        if name.trim().is_empty() {
            return Err(refused(format!("hidden.{index}"), "validation.required"));
        }
        if is_placed(&placed, &name) {
            return Err(refused(format!("hidden.{index}"), "validation.distinct"));
        }
        placed.push(PlacedWidget {
            hidden: true,
            ..PlacedWidget::new(name)
        });
    }
    Ok(placed)
}
