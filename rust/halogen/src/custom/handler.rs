use std::any::TypeId;
use std::future::Future;

use laravel::auth::{Access, Authenticated};
use laravel::http::{IntoResponse, Json, Request, Response};
use laravel::prelude::Inject;
use laravel::routing::Params;
use laravel::url;
use laravel::validation::ValidatesRequest;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

use super::page::{CustomPage, RegisteredPage, authorize};
use crate::macro_support::hooked;
use crate::panel::AbilityList;
use crate::resource::BoxFuture;
use crate::{Admin, Panel, PanelId, PolicyAbility};

/// A typed `POST` handler of the custom page `P`, at `{panel}/{slug}/{NAME}`, such as moving a meetup
/// to the day that the user drops it on:
///
/// ```ignore
/// #[laravel::input]
/// pub struct MoveMeetupInput {
///     pub meetup: i64,
///     #[validate(date)]
///     pub day: String,
/// }
///
/// #[derive(Serialize)]
/// pub struct MovedMeetup { pub message: String }
///
/// pub struct MoveMeetup;
///
/// impl PageHandler<CalendarPage> for MoveMeetup {
///     const NAME: &'static str = "move-meetup";
///     type Input = MoveMeetupInput;
///     type Output = MovedMeetup;
///
///     async fn authorize(user: &User) -> laravel::Result<Access> {
///         Ok(Access::from(AdminPolicy::schedule_meetups(user)))
///     }
///
///     async fn handle(user: &User, input: MoveMeetupInput) -> laravel::Result<MovedMeetup> { .. }
/// }
/// ```
///
/// The request carries the input as JSON, which its rules validate, as `Valid<Input>` does: invalid
/// input is a `422` with the fields' errors. The handler runs under the page's policy and its own
/// `authorize`, whose denial is a `403` with its message, in a database transaction when the panel's
/// [`database_transactions`](crate::Panel::database_transactions) is on, and answers its output as
/// JSON, which the component's schema describes. [`url`](Self::url) is its typed URL.
#[diagnostic::on_unimplemented(
    message = "`{Self}` isn't a handler of the page `{P}`",
    label = "no `impl halogen::custom::PageHandler<{P}>` for this type",
    note = "implement `halogen::custom::PageHandler<{P}>` for `{Self}`, and add it to the page's `handlers`"
)]
pub trait PageHandler<P: CustomPage>: Send + Sync + 'static {
    /// The handler's path segment under the page, in kebab case, such as `move-meetup`.
    const NAME: &'static str;

    /// What the request's JSON body holds, which its rules validate: a `#[laravel::input]` struct.
    type Input: DeserializeOwned + ValidatesRequest + Send;

    /// What the handler answers, as JSON.
    type Output: Serialize + Send;

    /// The handler's type's name, such as `MoveMeetup`, which names its own
    /// [`authorize`](Self::authorize) for the panel's [`abilities`](crate::AnyPanel::abilities) and
    /// its [`authorize_with`](crate::Panel::authorize_with) hooks: `MoveMeetup::authorize`. Empty, by
    /// default, leaves the check unnamed, so that it runs as written.
    const OWNER: &'static str = "";

    /// Whether `user`, who may open the page, may call the handler. Everyone who may open the page
    /// may by default.
    fn authorize(user: &P::User) -> impl Future<Output = laravel::Result<Access>> + Send {
        let _ = user;
        async { Ok(Access::allow()) }
    }

    /// Handles the validated `input` for `user`.
    fn handle(user: &P::User, input: Self::Input) -> impl Future<Output = laravel::Result<Self::Output>> + Send;

    /// The handler's absolute URL in the admin panel, which follows the request's tenant and the
    /// parameters in the page's address, for the component to post to.
    ///
    /// # Errors
    ///
    /// Fails when the admin panel doesn't register the page.
    fn url() -> laravel::Result<String>
    where
        Self: Sized,
    {
        Self::url_in::<Admin>()
    }

    /// The handler's absolute URL in the panel `W`, as the page's [`url_in`](CustomPage::url_in) is,
    /// such as `MoveMeetup::url_in::<Write>()`.
    ///
    /// # Errors
    ///
    /// Fails when the panel `W` doesn't register the page.
    fn url_in<W: PanelId>() -> laravel::Result<String>
    where
        Self: Sized,
    {
        let mut params = crate::tenancy::route_params_in::<W>();
        params.extend(super::params_in(P::SLUG));
        params.push(("handler", Self::NAME.to_owned()));
        url::route(handle::<P, W>, params)
    }
}

pub(super) type Run<U> = for<'a> fn(&'a U, &'a Request, bool) -> BoxFuture<'a, Response>;

type Authorize<U> = for<'a> fn(&'a U) -> BoxFuture<'a, Access>;

struct Handler<U> {
    name: &'static str,
    run: Run<U>,
    // Its own `authorize`, after the panel's hooks.
    ability: Option<PolicyAbility>,
    handler: TypeId,
    authorize: Authorize<U>,
}

/// The typed `POST` handlers of the custom page `P`, which its
/// [`handlers`](CustomPage::handlers) lists.
pub struct PageHandlers<P: CustomPage> {
    handlers: Vec<Handler<P::User>>,
}

impl<P: CustomPage> std::fmt::Debug for PageHandlers<P> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("PageHandlers").finish_non_exhaustive()
    }
}

impl<P: CustomPage> PageHandlers<P> {
    /// No handlers.
    pub fn new() -> Self {
        Self { handlers: Vec::new() }
    }

    /// Adds the handler `H`, which each panel that registers the page routes.
    ///
    /// # Panics
    ///
    /// When the page has a handler of the same name, or the name is `actions`, which the page's
    /// header actions take, or isn't one kebab-case path segment.
    #[track_caller]
    pub fn add<H: PageHandler<P>>(mut self) -> Self {
        let name = H::NAME;
        assert!(
            !name.is_empty()
                && name
                    .bytes()
                    .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-'),
            "the handler name `{name}` of the page `{}` isn't one kebab-case path segment",
            P::SLUG,
        );
        assert!(
            name != "actions",
            "the handler name `actions` is the page's header actions'"
        );
        assert!(
            self.handlers.iter().all(|added| added.name != name),
            "the handler `{name}` is added twice to the page `{}`",
            P::SLUG,
        );
        self.handlers.push(Handler {
            name,
            run: run::<P, H>,
            ability: PolicyAbility::authorize(H::OWNER, false),
            handler: TypeId::of::<H>(),
            authorize: authorize_handler::<P, H>,
        });
        self
    }

    // Each handler's own `authorize`, which takes the user alone.
    pub(super) fn list_abilities<'p>(&'p self, list: &mut AbilityList<'p, P::User>) {
        for handler in &self.handlers {
            let authorize = handler.authorize;
            list.own("a handler of ", handler.ability, handler.handler, move |user| {
                Box::pin(async move { Ok(authorize(user).await?.allowed()) })
            });
        }
    }

    pub(super) fn is_empty(&self) -> bool {
        self.handlers.is_empty()
    }

    pub(super) fn find(&self, name: &str) -> Option<Run<P::User>> {
        self.handlers
            .iter()
            .find(|handler| handler.name == name)
            .map(|handler| handler.run)
    }
}

impl<P: CustomPage> Default for PageHandlers<P> {
    fn default() -> Self {
        Self::new()
    }
}

// The handler's own `authorize`, after the panel's hooks.
fn authorize_handler<P: CustomPage, H: PageHandler<P>>(user: &P::User) -> BoxFuture<'_, Access> {
    hooked(
        PolicyAbility::authorize(H::OWNER, false),
        Some(user),
        Box::pin(H::authorize(user)),
    )
}

fn run<'a, P: CustomPage, H: PageHandler<P>>(
    user: &'a P::User,
    request: &'a Request,
    transactions: bool,
) -> BoxFuture<'a, Response> {
    Box::pin(async move {
        authorize_handler::<P, H>(user).await?.authorize()?;
        let input: H::Input = request.validate().await?;
        let output = crate::page::transaction(transactions, Box::pin(H::handle(user, input))).await?;
        Ok(Json(output).into_response())
    })
}

#[derive(Deserialize)]
pub(crate) struct HandlerSegment {
    handler: String,
}

pub(crate) async fn handle<P: CustomPage, I: PanelId>(
    panel: Inject<Panel<P::User, I>>,
    Authenticated(user): Authenticated<P::User>,
    Params(HandlerSegment { handler: name }): Params<HandlerSegment>,
    mut request: Request,
) -> laravel::Result<Response> {
    let run = panel
        .pages
        .iter()
        .find(|page| page.page_type() == TypeId::of::<P>())
        .and_then(|page| page.as_any().downcast_ref::<RegisteredPage<P>>())
        .and_then(|page| page.handler(&name))
        .ok_or_else(|| laravel::abort(404))?;
    authorize::<P>(&user).await?.authorize()?;
    request.load_input().await?;
    run(&user, &request, panel.writes.database_transactions).await
}
