use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde_json::{Map, Value, json};

use crate::http::PanelUser;
use crate::{Panel, TableQuery};

pub async fn index<U: PanelUser>(
    panel: Inject<Panel<U>>,
    Authenticated(user): Authenticated<U>,
    Params(slug): Params<String>,
    request: Request,
) -> laravel::Result<Page> {
    let resource = panel.find(&slug)?;
    let query = TableQuery::parse(request.uri().query().unwrap_or_default());
    let records = resource.index(&user, query.clone()).await?;
    let schema = resource.index_schema(&user).await?;
    let can_create = resource.can_create(&user).await?;
    Ok(inertia::render(
        "Halogen/Resources/Index",
        props! { resource => schema, records => records, query => query, canCreate => can_create },
    )
    .without_ssr())
}

pub async fn create<U: PanelUser>(
    panel: Inject<Panel<U>>,
    Authenticated(user): Authenticated<U>,
    Params(slug): Params<String>,
) -> laravel::Result<Page> {
    let resource = panel.find(&slug)?;
    if !resource.can_create(&user).await? {
        return Err(laravel::abort(403));
    }
    Ok(inertia::render("Halogen/Resources/Create", props! { resource => resource.schema() }).without_ssr())
}

pub async fn store<U: PanelUser>(
    panel: Inject<Panel<U>>,
    Authenticated(user): Authenticated<U>,
    Params(slug): Params<String>,
    Json(input): Json<Map<String, Value>>,
) -> laravel::Result<Redirect> {
    let stored = panel.find(&slug)?.store(&user, input).await.map(drop);
    respond(&panel, &slug, stored, "Created.")
}

pub async fn edit<U: PanelUser>(
    panel: Inject<Panel<U>>,
    Authenticated(user): Authenticated<U>,
    Params((slug, key)): Params<(String, String)>,
) -> laravel::Result<Page> {
    let resource = panel.find(&slug)?;
    let record = resource.show(&user, &key).await?;
    Ok(inertia::render(
        "Halogen/Resources/Edit",
        props! { resource => resource.schema(), record => record },
    )
    .without_ssr())
}

pub async fn update<U: PanelUser>(
    panel: Inject<Panel<U>>,
    Authenticated(user): Authenticated<U>,
    Params((slug, key)): Params<(String, String)>,
    Json(input): Json<Map<String, Value>>,
) -> laravel::Result<Redirect> {
    let updated = panel.find(&slug)?.update(&user, &key, input).await.map(drop);
    respond(&panel, &slug, updated, "Saved.")
}

pub async fn destroy<U: PanelUser>(
    panel: Inject<Panel<U>>,
    Authenticated(user): Authenticated<U>,
    Params((slug, key)): Params<(String, String)>,
) -> laravel::Result<Redirect> {
    let destroyed = panel.find(&slug)?.destroy(&user, &key).await;
    respond(&panel, &slug, destroyed, "Deleted.")
}

/// A denied write shows a toast on the previous page rather than replacing it with an error page.
fn respond<U: PanelUser>(
    panel: &Panel<U>,
    slug: &str,
    result: laravel::Result<()>,
    message: &str,
) -> laravel::Result<Redirect> {
    match result {
        Ok(()) => {
            inertia::flash("toast", json!({ "type": "success", "message": message }))?;
            Ok(Redirect::to(panel.url(&format!("/{slug}"))))
        }
        Err(error) if error.status() == StatusCode::FORBIDDEN => {
            inertia::flash("toast", json!({ "type": "error", "message": error.to_string() }))?;
            Ok(Redirect::back())
        }
        Err(error) => Err(error),
    }
}
