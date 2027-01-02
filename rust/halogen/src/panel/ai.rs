use std::borrow::Cow;
use std::sync::{Arc, OnceLock};

use laravel::config::Config;
use laravel::queue::BatchId;
use serde_json::{Map, Value};

use super::pages::PageActionRunner;
use super::{AnyPanel, Panel};
use crate::PanelUser;
use crate::action::run::RunInput;
use crate::action::{ActionResult, AnyPanelAction, PanelAction, QueuedRun};
use crate::ai::oauth::enterprise::EnterpriseAuthorization;
use crate::ai::{AccessTokens, Mcp, Oauth};
use crate::api::Api;
use crate::api::routes::{FILES, SEGMENTS};
use crate::assistant::{Assistant, ConversationStore, Conversations};
use crate::mcp::ScreenDocuments;
use crate::page::AnyPage;
use crate::panel_id::PanelId;
use crate::records::{ExposedAction, file_places};
use crate::screens::{ScreenStore, Screens};
use crate::store::{AccessTokenStore, EnterpriseIdentityStore, OauthStore};

pub(crate) struct Ai<U> {
    pub(crate) assistant: Option<Assistant<U>>,
    pub(crate) conversations: Option<Conversations<U>>,
    pub(crate) screens: Option<Screens<U>>,
    pub(crate) access_tokens: Option<AccessTokens<U>>,
    pub(crate) mcp: Option<Mcp>,
    pub(crate) oauth: Option<Oauth<U>>,
    pub(crate) has_registration: bool,
    pub(crate) api: Option<Api>,
    pub(crate) openapi: Arc<OnceLock<String>>,
    pub(crate) screen_documents: Arc<ScreenDocuments>,
}

impl<U> Default for Ai<U> {
    fn default() -> Self {
        Self {
            assistant: None,
            conversations: None,
            screens: None,
            access_tokens: None,
            mcp: None,
            oauth: None,
            has_registration: false,
            api: None,
            openapi: Arc::default(),
            screen_documents: Arc::default(),
        }
    }
}

impl<U> Clone for Ai<U> {
    fn clone(&self) -> Self {
        Self {
            assistant: self.assistant.clone(),
            conversations: self.conversations.clone(),
            screens: self.screens.clone(),
            access_tokens: self.access_tokens.clone(),
            mcp: self.mcp.clone(),
            oauth: self.oauth.clone(),
            has_registration: self.has_registration,
            api: self.api.clone(),
            openapi: Arc::clone(&self.openapi),
            screen_documents: Arc::clone(&self.screen_documents),
        }
    }
}

impl<U: PanelUser, I: PanelId> Panel<U, I> {
    /// Keeps the users' personal access tokens, with which AI clients act as them, in the table of the
    /// model `S`, which `#[derive(halogen::AccessTokenStore)]` declares and `halogen:install --ai` writes.
    /// `halogen:prune` deletes the tokens that expired or were revoked more than a day ago.
    pub fn access_tokens<S: AccessTokenStore<U> + laravel::model::Model>(mut self) -> Self {
        self.checks.sets("access_tokens");
        self.ai.access_tokens = Some(AccessTokens::of::<S>());
        self
    }

    /// Serves the panel's MCP server at `{panel}/mcp`, and in a panel with tenants under each tenant
    /// at `{panel}/{tenant}/mcp` too, with `mcp`'s settings, such as
    /// `Mcp::new().token_prefix("forge_").max_token_lifetime(30.days())`, through which AI clients
    /// act as the panel's users with a [personal access token](Panel::access_tokens) or, with
    /// [`Panel::oauth`], an OAuth access token, each within its grant. The route has no session and no
    /// CSRF token: the resource server authenticates each request, and answers a client without a
    /// credential with MCP's `401` challenge rather than the login page. The protected resource's
    /// metadata answers at `/.well-known/oauth-protected-resource{panel}/mcp`. Each resource opens
    /// what its [`AiAccess`](crate::ai::AiAccess) declares, nothing by default.
    pub fn mcp(mut self, mcp: Mcp) -> Self {
        self.checks.sets("mcp");
        self.ai.mcp = Some(mcp);
        self
    }

    /// Serves the panel's HTTP API at `{panel}/api`, or in a panel with tenants under each tenant at
    /// `{panel}/{tenant}/api`, with `api`'s settings, such as `Api::new().search()`, through which
    /// scripts act as the panel's users with a [personal access token](Panel::access_tokens) or, with
    /// [`Panel::oauth`], an OAuth access token, within its scopes and the user's policies. Its routes
    /// have no session, no CSRF token and no Inertia: a request without a credential gets a `401`
    /// challenge as a problem, never the login page. Each resource opens what its
    /// [`ApiAccess`](crate::api::ApiAccess) declares, nothing by default, and
    /// `GET {panel}/api/openapi.json` describes it.
    ///
    /// The panel fails to boot when it takes neither personal access tokens nor OAuth tokens.
    pub fn api(mut self, api: Api) -> Self {
        self.checks.sets("api");
        self.ai.api = Some(api);
        self
    }

    /// Turns the panel's assistant on, with `assistant`'s settings, for the users whom it admits. It
    /// acts as the signed-in user, through the panel's own reads, writes and actions, under each
    /// resource's [`fn ai`](crate::ai::AiAccess) and its policies, and asks before each write. Only
    /// the host turns it on: a plugin that does fails the boot.
    ///
    /// The panel fails to boot without [`conversations`](Self::conversations).
    pub fn assistant(mut self, assistant: Assistant<U>) -> Self {
        self.checks.sets("assistant");
        self.checks.host_only("assistant");
        self.ai.assistant = Some(assistant);
        self
    }

    /// Keeps the users' conversations with the [`assistant`](Self::assistant) in the tables of the
    /// model `S`, which `#[derive(halogen::ConversationStore)]` declares and `halogen:install
    /// --assistant` writes.
    pub fn conversations<S: ConversationStore<U> + laravel::model::Model>(mut self) -> Self {
        self.checks.sets("conversations");
        self.ai.conversations = Some(crate::assistant::of::<S, U>());
        self
    }

    /// Keeps the screens that the [`assistant`](Self::assistant) composed and the users saved, in the
    /// table of the model `S`, which `#[derive(halogen::ScreenStore)]` declares and `halogen:install
    /// --assistant` writes. The panel fails to boot without an assistant.
    pub fn screens<S: ScreenStore<U> + laravel::model::Model>(mut self) -> Self {
        self.checks.sets("screens");
        self.ai.screens = Some(crate::screens::of::<S, U>());
        self
    }

    /// Adds the action `A` to the panel, which no page and no menu shows, for the panel's API, MCP
    /// server and assistant to run on no record: `.action::<RebuildIndex>().api(Api::new().action::<RebuildIndex>())`.
    /// A panel [`without_ui`](Self::without_ui) has no other action than its resources'. One with pages
    /// opens a page's header action the same way, without adding it here.
    ///
    /// The panel fails to boot when none of its API, its MCP server and its assistant opens `A`, and when
    /// it adds `A` twice.
    ///
    /// # Panics
    ///
    /// When `A` takes the name of a built-in action, or its modal can't be submitted.
    #[track_caller]
    pub fn action<A: PanelAction<U>>(mut self) -> Self {
        let action = AnyPanelAction::new::<A>();
        if self.actions.iter().any(|known| known.name() == action.name()) {
            self.checks.problem(format!(
                "it adds the action `{}` twice, or two actions of that name: add each once",
                action.name()
            ));
            return self;
        }
        self.actions.push(Arc::new(action));
        self
    }

    /// Turns on the panel's OAuth 2.1 authorization server, with which clients such as Claude and
    /// ChatGPT connect to its [MCP server](Self::mcp) and its [HTTP API](Self::api) as a user, once
    /// the user allows them on the panel's consent page. Each token works at the server that it was
    /// issued for alone. The server's tables are those of the host type `S`, which
    /// `#[derive(halogen::OauthStore)]` declares over the models that `halogen:install --ai` writes:
    /// the clients, the users' consents, the authorization codes, the tokens, and the links between an
    /// organization's identity provider's users and the panel's, which its grant finds a user
    /// through. `halogen:prune` deletes the codes and tokens that expired or were revoked more than a
    /// day ago.
    ///
    /// The panel fails to boot when it serves neither an MCP server nor an HTTP API.
    pub fn oauth<S: OauthStore<U> + EnterpriseIdentityStore<U>>(mut self) -> Self {
        self.checks.sets("oauth");
        self.ai.oauth = Some(Oauth::of::<S>());
        self
    }

    /// Lets clients without a Client ID Metadata Document register themselves (RFC 7591) at
    /// `{panel}/oauth/register`, as a fallback for those that predate the documents. Off unless set,
    /// since a registration is a client that nobody vouches for.
    ///
    /// The panel fails to boot without [`oauth`](Self::oauth).
    pub fn dynamic_client_registration(mut self) -> Self {
        self.ai.has_registration = true;
        self
    }
}

impl<U> AnyPanel<U> {
    pub(crate) fn mcp_settings(&self) -> Cow<'_, Mcp> {
        self.ai
            .mcp
            .as_ref()
            .map_or_else(|| Cow::Owned(Mcp::default()), Cow::Borrowed)
    }
}

// An action that the API or the MCP server opens outside the resources: one of a page's header, or the panel's own.
pub(crate) enum OpenAction<'a, U> {
    OfPage(PageActionRunner<U>),
    OfPanel(&'a AnyPanelAction<U>),
}

impl<U: PanelUser> AnyPanel<U> {
    // The boot found one place alone for each name that an interface opens.
    pub(crate) fn open_action(&self, name: &str) -> Option<OpenAction<'_, U>> {
        let of_panel = self.actions.iter().find(|action| action.name() == name);
        match of_panel {
            Some(action) => Some(OpenAction::OfPanel(action)),
            None => self
                .page_actions
                .iter()
                .find(|runner| (runner.names)(self).iter().any(|action| action == name))
                .map(|runner| OpenAction::OfPage(*runner)),
        }
    }
}

impl<U: PanelUser> AnyPanel<U> {
    /// Why the context's tenant can't run `action`, whose page or else the panel needs its subscription.
    pub(crate) async fn unsubscribed_from(&self, action: &OpenAction<'_, U>) -> laravel::Result<Option<String>> {
        if self.gates(action) {
            self.unsubscribed().await
        } else {
            Ok(None)
        }
    }

    pub(crate) fn gates(&self, action: &OpenAction<'_, U>) -> bool {
        let own = action.page(self).and_then(|page| page.requires_tenant_subscription());
        own.unwrap_or(self.tenancy.requires_subscription)
    }
}

impl<U: PanelUser> OpenAction<'_, U> {
    // The page whose header holds the action, or none for the panel's own.
    pub(crate) fn page<'p>(&self, panel: &'p AnyPanel<U>) -> Option<&'p dyn AnyPage<U>> {
        match self {
            Self::OfPage(runner) => {
                let mut pages = panel.pages.iter();
                pages.find(|page| page.page_type() == runner.page).map(|page| &**page)
            }
            Self::OfPanel(_) => None,
        }
    }

    // Fails for a user who may not open the page or run the action.
    pub(crate) async fn exposed(&self, panel: &AnyPanel<U>, user: &U, name: &str) -> laravel::Result<ExposedAction> {
        match self {
            Self::OfPage(runner) => (runner.exposed)(panel, user, name).await,
            Self::OfPanel(action) => action.exposed(user).await,
        }
    }

    pub(crate) async fn run(
        &self,
        panel: &AnyPanel<U>,
        user: &U,
        name: &str,
        input: RunInput,
    ) -> laravel::Result<ActionResult> {
        match self {
            Self::OfPage(runner) => (runner.run)(panel, user, name, input).await,
            Self::OfPanel(action) => action.run_in(panel, user, input).await,
        }
    }

    // A queued action of a page's header goes on the queue, as from the page.
    pub(crate) async fn run_or_queue(
        &self,
        panel: &AnyPanel<U>,
        user: &U,
        name: &str,
        input: Map<String, Value>,
    ) -> laravel::Result<OpenRun> {
        let mut result = self.run(panel, user, name, RunInput::new(input)).await?;
        let (Some(page), Some(pending)) = (self.page(panel), result.take_pending_queue()) else {
            return Ok(OpenRun::Ran(Box::new(result)));
        };
        let run = QueuedRun::page(user, (page.slug(), name, &pending.label), pending.input).options(pending.options);
        let batch = crate::action::queued::dispatch(user, run).await?;
        Ok(OpenRun::Queued {
            batch,
            label: pending.label,
        })
    }
}

pub(crate) enum OpenRun {
    Ran(Box<ActionResult>),
    Queued { batch: BatchId, label: String },
}

pub(crate) fn problems<U: PanelUser>(panel: &AnyPanel<U>, config: Option<&Config>) -> Vec<String> {
    let mut problems = mcp_problems(panel);
    problems.extend(assistant_problems(panel));
    problems.extend(api_problems(panel));
    problems.extend(unopened_actions(panel));
    problems.extend(identity_provider_problem(panel, config));
    problems
}

fn assistant_problems<U: PanelUser>(panel: &AnyPanel<U>) -> Vec<String> {
    let mut problems = Vec::new();
    match &panel.ai.assistant {
        Some(assistant) => {
            problems.extend(assistant.problems());
            problems.extend(open_action_problems(panel, "its assistant proposes", &assistant.actions));
            if panel.ai.conversations.is_none() {
                problems.push(
                    "its assistant keeps each user's conversations, and the panel keeps none: add \
                     `.conversations::<S>()`, with the model that `halogen:install --assistant` writes"
                        .to_owned(),
                );
            }
            if assistant.share_screens_for.is_some() && panel.ai.screens.is_none() {
                problems.push(
                    "its assistant's `share_screens_for` shares the saved screens, and the panel keeps none: add \
                     `.screens::<S>()`, with the model that `halogen:install --assistant` writes"
                        .to_owned(),
                );
            }
        }
        None if panel.ai.screens.is_some() => problems.push(
            "it keeps the screens that its assistant composes, and has no assistant: add `.assistant(Assistant::new())`, \
             or drop `.screens::<S>()`"
                .to_owned(),
        ),
        None => {}
    }
    if panel.ai.assistant.is_none() {
        let asking = panel
            .resources
            .iter()
            .filter(|resource| resource.schema().ai_access().discussion_fields().is_some());
        problems.extend(asking.map(|resource| {
            format!(
                "its `{}` resource lets people ask an assistant that the panel lacks: add `.assistant(Assistant::new())`, \
                 or drop `discussion_fields`",
                resource.identity().slug()
            )
        }));
    }
    problems
}

// The environment names the provider, so the boot refuses one that the token endpoint couldn't trust.
fn identity_provider_problem<U>(panel: &AnyPanel<U>, config: Option<&Config>) -> Option<String> {
    panel.ai.oauth.as_ref()?;
    let problem = config?.get::<EnterpriseAuthorization>()?.problem()?;
    Some(format!("its OAuth server: {problem}"))
}

fn mcp_problems<U: PanelUser>(panel: &AnyPanel<U>) -> Vec<String> {
    let mut problems = Vec::new();
    let ai = &panel.ai;
    if let Some(mcp) = &ai.mcp {
        if ai.access_tokens.is_none() && ai.oauth.is_none() {
            problems.push(
                "its MCP server accepts no credential: keep personal access tokens with `.access_tokens::<S>()`, \
                 or let clients ask for access with `.oauth::<S>()`"
                    .to_owned(),
            );
        }
        problems.extend(limit_problems("its MCP server", mcp.rate_limit, mcp.write_rate_limit));
        problems.extend(open_action_problems(panel, "its MCP server opens", &mcp.actions));
    }
    if ai.oauth.is_some() && ai.mcp.is_none() && ai.api.is_none() {
        problems.push(
            "its OAuth server issues tokens for an MCP server or an HTTP API, which the panel has neither of: add \
             `.mcp(Mcp::new())` or `.api(Api::new())`, or drop `.oauth::<S>()`"
                .to_owned(),
        );
    }
    if ai.has_registration && ai.oauth.is_none() {
        problems.push("it lets clients register without an authorization server: add `.oauth::<S>()`".to_owned());
    }
    problems
}

fn api_problems<U: PanelUser>(panel: &AnyPanel<U>) -> Vec<String> {
    let Some(api) = &panel.ai.api else {
        return Vec::new();
    };
    let mut problems = Vec::new();
    if !crate::api::auth::takes_credentials(panel) {
        problems.push(
            "its API accepts no credential: keep personal access tokens with `.access_tokens::<S>()`, or let \
             clients ask for access with `.oauth::<S>()`"
                .to_owned(),
        );
    }
    for resource in &panel.resources {
        let slug = resource.identity().slug();
        let parent = panel
            .parent_of(&**resource)
            .filter(|_| slug == FILES && resource.schema().api_access().is_open());
        if let Some(parent) = parent.filter(|parent| !file_places(&***parent, parent.schema().api_access()).is_empty())
        {
            problems.push(format!(
                "the `{slug}` resource opens to the API under `{}`, whose records serve their files at `/{FILES}`: give \
                 it another slug",
                parent.identity().slug()
            ));
        }
        if resource.schema().api_access().is_open() && SEGMENTS.contains(&slug) {
            problems.push(format!(
                "the `{slug}` resource opens to the API, whose own `/{slug}` path would shadow it: give it \
                 another slug"
            ));
        }
    }
    problems.extend(limit_problems("its API", api.rate_limit, api.write_rate_limit));
    problems.extend(open_action_problems(panel, "its API serves", &api.actions));
    if api.has_search && !panel.has_ui {
        problems.push(
            "its API searches the records with the global search, whose results lead to pages that a panel \
             without UI has none of: drop `.search()`"
                .to_owned(),
        );
    }
    problems
}

// The framework has no limit of 0.
fn limit_problems(server: &str, calls: u32, writes: u32) -> impl Iterator<Item = String> {
    [("calls", calls), ("writes", writes)]
        .into_iter()
        .filter(|(_, limit)| *limit == 0)
        .map(move |(counted, _)| format!("{server} takes 0 {counted} a minute from a user: let it take 1 or more"))
}

// Only a program runs the panel's own actions, so one that neither interface opens runs for nobody.
fn unopened_actions<U: PanelUser>(panel: &AnyPanel<U>) -> impl Iterator<Item = String> {
    let ai = &panel.ai;
    let is_open = |name: &str| {
        ai.mcp.as_ref().is_some_and(|mcp| mcp.actions.contains(&name))
            || ai.api.as_ref().is_some_and(|api| api.actions.contains(&name))
            || ai
                .assistant
                .as_ref()
                .is_some_and(|assistant| assistant.actions.contains(&name))
    };
    panel
        .actions
        .iter()
        .map(|action| action.name())
        .filter(move |name| !is_open(name))
        .map(|name| {
            format!(
                "it adds the action `{name}`, which none of its API, its MCP server and its assistant opens: open it \
                 with `.action::<A>()` on its `Api`, its `Mcp` or its `Assistant`, or show it in the user menu with \
                 `MenuItem::action`"
            )
        })
}

fn open_action_problems<U: PanelUser>(panel: &AnyPanel<U>, interface: &str, names: &[&'static str]) -> Vec<String> {
    let mut problems = Vec::new();
    for name in names {
        let pages: Vec<&str> = panel
            .page_actions
            .iter()
            .filter(|runner| (runner.names)(panel).iter().any(|action| action == name))
            .filter_map(|runner| {
                let page = panel.pages.iter().find(|page| page.page_type() == runner.page)?;
                Some(page.slug())
            })
            .collect();
        let is_panel_s = panel.actions.iter().any(|action| action.name() == *name);
        match (pages.as_slice(), is_panel_s) {
            ([], false) => problems.push(format!(
                "{interface} the action `{name}`, which no page of the panel runs and the panel doesn't add: add it \
                 to a page's header actions, or to the panel with `Panel::action`"
            )),
            ([_], false) | ([], true) => {}
            ([page, ..], true) => problems.push(format!(
                "{interface} the action `{name}`, which the page `{page}` runs and the panel adds: keep it in one of \
                 them"
            )),
            (pages, false) => problems.push(format!(
                "{interface} the action `{name}`, which the pages {} all run: keep it in one page's header",
                pages
                    .iter()
                    .map(|page| format!("`{page}`"))
                    .collect::<Vec<_>>()
                    .join(", ")
            )),
        }
    }
    problems
}
