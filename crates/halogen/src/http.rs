use std::sync::Arc;

use laravel::auth::{Auth, Authenticatable, Authenticated};
use laravel::container::Inject;
use laravel::cookie::EncryptCookies;
use laravel::hash::Password;
use laravel::head::{Head, Robots};
use laravel::http::middleware::PreventRequestForgery;
use laravel::http::{IntoResponse, Json, Middleware, MiddlewareGroup, Next, Redirect, Request, Response};
use laravel::inertia::{self, Page, Props, RootPage, props};
use laravel::routing::{Params, Router};
use laravel::session::StartSession;
use laravel::view::Html;
use serde_json::{Map, Value, json};

use crate::resource::{Ability, DynResource, QuerySpec};

pub(crate) struct State<U> {
    pub path: &'static str,
    pub brand: &'static str,
    pub resources: Vec<Arc<dyn DynResource<U>>>,
}

impl<U: 'static> State<U> {
    fn resource(&self, slug: &str) -> laravel::Result<&dyn DynResource<U>> {
        self.resources.iter().find(|r| r.slug() == slug).map(|r| &**r).ok_or_else(|| laravel::abort(404))
    }

    fn url(&self, path: &str) -> String {
        laravel::url::to(&format!("{}{path}", self.path))
    }
}

pub(crate) trait User: Authenticatable + Send + Sync + 'static {}
impl<U: Authenticatable + Send + Sync + 'static> User for U {}

pub(crate) fn routes<U: User>(route: &mut Router, state: Arc<State<U>>) {
    let stack = MiddlewareGroup::new()
        .with(EncryptCookies::default())
        .with(StartSession)
        .with(PreventRequestForgery::new())
        .with(inertia::middleware(HalogenInertia(state.clone())));
    let head = Head::new()
        .exact_title(state.brand)
        .title_template(format!("%s · {}", state.brand))
        .robots([Robots::NoIndex, Robots::NoFollow]);

    route.prefix(state.path).middleware(stack).with_head(head).group(move |route| {
        route.get("/login", login_page);
        route.post("/login", login::<U>);

        route.middleware(Authenticate(state.clone())).group(|route| {
            route.post("/logout", logout::<U>);
            route.get("/", dashboard);
            route.get("/{resource}", index::<U>);
            route.get("/{resource}/create", create::<U>);
            route.post("/{resource}", store::<U>);
            route.get("/{resource}/{key}/edit", edit::<U>);
            route.patch("/{resource}/{key}", update::<U>);
            route.delete("/{resource}/{key}", destroy::<U>);
            route.fallback(async || laravel::abort(404));
        });
    });
}

struct HalogenInertia<U>(Arc<State<U>>);

impl<U: User> inertia::Middleware for HalogenInertia<U> {
    fn root_view(&self, page: &RootPage<'_>) -> laravel::Result<Html> {
        page.view("halogen::app").render()
    }

    fn version(&self) -> Option<String> {
        Some(laravel::url::vendor_asset("halogen", "app.js"))
    }

    async fn share(&self, request: &Request) -> laravel::Result<Props> {
        let mut navigation = Vec::new();
        if let Some(user) = request.user::<U>().await? {
            for resource in &self.0.resources {
                if resource.can(&user, Ability::ViewAny).await? {
                    navigation.push(resource.schema());
                }
            }
        }
        Ok(props! { halogen => json!({ "path": self.0.path, "brand": self.0.brand, "navigation": navigation }) })
    }

    fn error_page(&self) -> Option<&str> {
        Some("Halogen/Error")
    }
}

struct Authenticate<U>(Arc<State<U>>);

impl<U: Send + Sync + 'static> Middleware for Authenticate<U> {
    async fn handle(&self, request: Request, next: Next) -> laravel::Result<Response> {
        if request.authenticated().await? {
            Ok(next.run(request).await)
        } else if request.expects_json() {
            Err(laravel::abort(401))
        } else {
            Ok(Redirect::to(self.0.url("/login")).into_response())
        }
    }
}

type Panel<U> = Inject<State<U>>;

#[laravel::input]
#[validate(anyone)]
struct Login {
    email: String,
    password: Password,
    #[serde(default)]
    remember: bool,
}

async fn login_page() -> Page {
    inertia::render("Halogen/Login", props! {}).without_ssr()
}

async fn login<U: User>(panel: Panel<U>, auth: Auth<U>, Json(form): Json<Login>) -> laravel::Result<Redirect> {
    auth.attempt(&form.email, &form.password).remember(form.remember).await?;
    Ok(Redirect::to(panel.url("")))
}

async fn logout<U: User>(panel: Panel<U>, auth: Auth<U>) -> laravel::Result<Redirect> {
    auth.logout().await?;
    Ok(Redirect::to(panel.url("/login")))
}

async fn dashboard() -> Page {
    inertia::render("Halogen/Dashboard", props! {}).without_ssr()
}

async fn index<U: User>(
    panel: Panel<U>,
    Authenticated(user): Authenticated<U>,
    Params(slug): Params<String>,
    request: Request,
) -> laravel::Result<Page> {
    let resource = panel.resource(&slug)?;
    let query = QuerySpec::from_query(request.uri().query().unwrap_or(""));
    let records = resource.list(&user, query.clone()).await?;
    let can_create = resource.can(&user, Ability::Create).await?;
    Ok(inertia::render(
        "Halogen/Resources/Index",
        props! { resource => resource.schema(), records => records, query => query, can_create => can_create },
    )
    .without_ssr())
}

async fn create<U: User>(
    panel: Panel<U>,
    Authenticated(user): Authenticated<U>,
    Params(slug): Params<String>,
) -> laravel::Result<Page> {
    let resource = panel.resource(&slug)?;
    if !resource.can(&user, Ability::Create).await? {
        return Err(laravel::abort(403));
    }
    Ok(inertia::render("Halogen/Resources/Form", props! { resource => resource.schema(), record => Value::Null }).without_ssr())
}

async fn edit<U: User>(
    panel: Panel<U>,
    Authenticated(user): Authenticated<U>,
    Params((slug, key)): Params<(String, String)>,
) -> laravel::Result<Page> {
    let resource = panel.resource(&slug)?;
    let record = resource.find(&user, &key).await?;
    Ok(inertia::render("Halogen/Resources/Form", props! { resource => resource.schema(), record => record }).without_ssr())
}

async fn store<U: User>(
    panel: Panel<U>,
    Authenticated(user): Authenticated<U>,
    Params(slug): Params<String>,
    Json(input): Json<Map<String, Value>>,
) -> laravel::Result<Redirect> {
    let done = panel.resource(&slug)?.save(&user, None, input).await.map(drop);
    after(&panel, &slug, done, "Created.")
}

async fn update<U: User>(
    panel: Panel<U>,
    Authenticated(user): Authenticated<U>,
    Params((slug, key)): Params<(String, String)>,
    Json(input): Json<Map<String, Value>>,
) -> laravel::Result<Redirect> {
    let done = panel.resource(&slug)?.save(&user, Some(&key), input).await.map(drop);
    after(&panel, &slug, done, "Saved.")
}

async fn destroy<U: User>(
    panel: Panel<U>,
    Authenticated(user): Authenticated<U>,
    Params((slug, key)): Params<(String, String)>,
) -> laravel::Result<Redirect> {
    let done = panel.resource(&slug)?.delete(&user, &key).await;
    after(&panel, &slug, done, "Deleted.")
}

/// A denied write shows a toast on the previous page rather than replacing it with an error page.
fn after<U: 'static>(panel: &State<U>, slug: &str, done: laravel::Result<()>, success: &str) -> laravel::Result<Redirect> {
    match done {
        Ok(()) => {
            inertia::flash("toast", json!({ "type": "success", "message": success }))?;
            Ok(Redirect::to(panel.url(&format!("/{slug}"))))
        }
        Err(error) if error.status() == 403 => {
            inertia::flash("toast", json!({ "type": "danger", "message": error.to_string() }))?;
            Ok(Redirect::back())
        }
        Err(error) => Err(error),
    }
}
