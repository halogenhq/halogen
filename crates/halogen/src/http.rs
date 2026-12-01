use std::sync::Arc;

use laravel::auth::{Auth, Authenticatable, Authenticated};
use laravel::cookie::EncryptCookies;
use laravel::hash::Password;
use laravel::http::middleware::PreventRequestForgery;
use laravel::http::{IntoResponse, Json, Middleware, MiddlewareGroup, Next, Redirect, Request, Response};
use laravel::inertia::{self, Page, Props, RootPage, props};
use laravel::routing::{Params, Router};
use laravel::session::StartSession;
use laravel::view::Html;
use serde_json::{Map, Value};

use crate::resource::{Ability, DynResource, QuerySpec};

pub(crate) struct State<U> {
    pub path: &'static str,
    pub resources: Vec<Arc<dyn DynResource<U>>>,
}

impl<U: 'static> State<U> {
    fn resource(&self, slug: &str) -> laravel::Result<&Arc<dyn DynResource<U>>> {
        self.resources.iter().find(|r| r.slug() == slug).ok_or_else(|| laravel::abort(404))
    }

    fn url(&self, path: &str) -> String {
        laravel::url::to(&format!("{}{path}", self.path))
    }
}

pub(crate) fn routes<U: Authenticatable + Send + Sync + 'static>(route: &mut Router, state: Arc<State<U>>) {
    let stack = MiddlewareGroup::new()
        .with(EncryptCookies::default())
        .with(StartSession)
        .with(PreventRequestForgery::new())
        .with(inertia::middleware(HalogenInertia(state.clone())));

    route.prefix(state.path).middleware(stack).group(move |route| {
        route.get("/login", login_page);
        let s = state.clone();
        route.post("/login", move |auth: Auth<U>, Json(form): Json<Login>| login(s.clone(), auth, form));

        route.middleware(Authenticate(state.clone())).group(move |route| {
            let s = state.clone();
            route.post("/logout", move |auth: Auth<U>| logout(s.clone(), auth));
            route.get("/", dashboard);

            let s = state.clone();
            route.get("/{resource}", move |Authenticated(user): Authenticated<U>, Params(slug): Params<String>, request: Request| {
                index(s.clone(), user, slug, QuerySpec::from_query(request.uri().query().unwrap_or("")))
            });
            let s = state.clone();
            route.get("/{resource}/create", move |Authenticated(user): Authenticated<U>, Params(slug): Params<String>| {
                create(s.clone(), user, slug)
            });
            let s = state.clone();
            route.post("/{resource}", move |Authenticated(user): Authenticated<U>, Params(slug): Params<String>, Json(input): Json<Map<String, Value>>| {
                save(s.clone(), user, slug, None, input)
            });
            let s = state.clone();
            route.get("/{resource}/{key}/edit", move |Authenticated(user): Authenticated<U>, Params(params): Params<(String, String)>| {
                edit(s.clone(), user, params)
            });
            let s = state.clone();
            route.patch("/{resource}/{key}", move |Authenticated(user): Authenticated<U>, Params((slug, key)): Params<(String, String)>, Json(input): Json<Map<String, Value>>| {
                save(s.clone(), user, slug, Some(key), input)
            });
            let s = state.clone();
            route.delete("/{resource}/{key}", move |Authenticated(user): Authenticated<U>, Params(params): Params<(String, String)>| {
                destroy(s.clone(), user, params)
            });
        });
    });
}

struct HalogenInertia<U>(Arc<State<U>>);

impl<U: Authenticatable + Send + Sync + 'static> inertia::Middleware for HalogenInertia<U> {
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
        Ok(props! { halogen => serde_json::json!({ "path": self.0.path, "navigation": navigation }) })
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

async fn login<U: Authenticatable>(state: Arc<State<U>>, auth: Auth<U>, form: Login) -> laravel::Result<Redirect> {
    auth.attempt(&form.email, &form.password).remember(form.remember).await?;
    Ok(Redirect::to(state.url("")))
}

async fn logout<U: Authenticatable>(state: Arc<State<U>>, auth: Auth<U>) -> laravel::Result<Redirect> {
    auth.logout().await?;
    Ok(Redirect::to(state.url("/login")))
}

async fn dashboard() -> Page {
    inertia::render("Halogen/Dashboard", props! {}).without_ssr()
}

async fn index<U: 'static>(state: Arc<State<U>>, user: U, slug: String, query: QuerySpec) -> laravel::Result<Page> {
    let resource = state.resource(&slug)?;
    let records = resource.list(&user, query.clone()).await?;
    let can_create = resource.can(&user, Ability::Create).await?;
    Ok(inertia::render(
        "Halogen/Resources/Index",
        props! { resource => resource.schema(), records => records, query => query, can_create => can_create },
    )
    .without_ssr())
}

async fn create<U: 'static>(state: Arc<State<U>>, user: U, slug: String) -> laravel::Result<Page> {
    let resource = state.resource(&slug)?;
    if !resource.can(&user, Ability::Create).await? {
        return Err(laravel::abort(403));
    }
    Ok(inertia::render("Halogen/Resources/Form", props! { resource => resource.schema(), record => Value::Null }).without_ssr())
}

async fn edit<U: 'static>(state: Arc<State<U>>, user: U, (slug, key): (String, String)) -> laravel::Result<Page> {
    let resource = state.resource(&slug)?;
    let record = resource.find(&user, &key).await?;
    Ok(inertia::render("Halogen/Resources/Form", props! { resource => resource.schema(), record => record }).without_ssr())
}

async fn save<U: 'static>(
    state: Arc<State<U>>,
    user: U,
    slug: String,
    key: Option<String>,
    input: Map<String, Value>,
) -> laravel::Result<Redirect> {
    state.resource(&slug)?.save(&user, key.as_deref(), input).await?;
    Ok(Redirect::to(state.url(&format!("/{slug}"))))
}

async fn destroy<U: 'static>(state: Arc<State<U>>, user: U, (slug, key): (String, String)) -> laravel::Result<Redirect> {
    state.resource(&slug)?.delete(&user, &key).await?;
    Ok(Redirect::to(state.url(&format!("/{slug}"))))
}
