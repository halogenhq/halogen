use std::collections::BTreeSet;

use laravel::time::ZonedDateTimeArithmetic;

use super::TestPanel;
use crate::ai::{Grant, Scope};
use crate::tenancy::tenant_id;
use crate::{PanelUser, Resource, Tenant};

/// A personal access token that a test creates for a user of the panel, as New token on their
/// profile would, without its confirmation: `app.halogen().access_token(&user)`, then the scopes,
/// the resources and the lifetime it needs, and `.create().await?`, which returns the plain text for
/// the `Authorization: Bearer ..` header of the test's requests to the panel's MCP server.
///
/// ```ignore
/// let token = app
///     .halogen()
///     .access_token(&editor)
///     .scopes([Scope::Read])
///     .only::<PostResource>()
///     .expires_in(30.days())
///     .create()
///     .await?;
/// ```
///
/// It holds [`Scope::Read`] over every resource for the panel's longest lifetime unless set, and its
/// creation dispatches [`AccessTokenCreated`](crate::events::AccessTokenCreated) as the profile's
/// does.
#[must_use = "a token is created only by `create`"]
pub struct TestAccessToken<'a, U, T> {
    panel: TestPanel<'a, U, T>,
    user: U,
    name: String,
    scopes: BTreeSet<Scope>,
    resources: Vec<String>,
    tenants: Option<BTreeSet<String>>,
    expires_in: Option<ZonedDateTimeArithmetic>,
}

impl<'a, U, T> std::fmt::Debug for TestAccessToken<'a, U, T> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("TestAccessToken")
            .field("name", &self.name)
            .field("resources", &self.resources)
            .finish_non_exhaustive()
    }
}

impl<'a, U: PanelUser, T> TestPanel<'a, U, T> {
    /// A personal access token of `user` for the test to create (see [`TestAccessToken`]).
    pub fn access_token(&self, user: &U) -> TestAccessToken<'a, U, T> {
        TestAccessToken {
            panel: self.clone(),
            user: user.clone(),
            name: "Test token".to_owned(),
            scopes: BTreeSet::new(),
            resources: Vec::new(),
            tenants: None,
            expires_in: None,
        }
    }
}

impl<U: PanelUser, T> TestAccessToken<'_, U, T> {
    /// Names the token, as the user would, such as `Claude Code`.
    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = name.into();
        self
    }

    /// Grants the token `scopes`, such as `[Scope::Read, Scope::Write]`.
    pub fn scopes(mut self, scopes: impl IntoIterator<Item = Scope>) -> Self {
        self.scopes.extend(scopes);
        self
    }

    /// Narrows the token to the resource `R`, beside any other that `only` names: every resource of
    /// the panel unless one does.
    pub fn only<R: Resource<U> + Default>(mut self) -> Self {
        self.resources.push(R::default().identity().slug().to_owned());
        self
    }

    /// Limits the token to `tenants`, such as `[&forge]`, beside any others that `only_tenants` names:
    /// wherever its user works unless one does.
    ///
    /// # Panics
    ///
    /// When a tenant serializes without its key.
    pub fn only_tenants<'t, M: Tenant>(mut self, tenants: impl IntoIterator<Item = &'t M>) -> Self {
        let ids = tenants
            .into_iter()
            .map(|tenant| tenant_id(tenant).expect("a tenant serializes with its key"));
        self.tenants.get_or_insert_default().extend(ids);
        self
    }

    /// Stops the token after `lifetime`, such as `30.days()`, within the panel's longest.
    pub fn expires_in(mut self, lifetime: impl Into<ZonedDateTimeArithmetic>) -> Self {
        self.expires_in = Some(lifetime.into());
        self
    }

    /// Stores the token in the panel's table and returns its plain text, inside the panel's and the
    /// tenant's scope as the profile's request would.
    ///
    /// # Errors
    ///
    /// Fails when the panel isn't registered, keeps no personal access tokens, or refuses the
    /// lifetime.
    pub async fn create(self) -> laravel::Result<String> {
        let Self {
            panel,
            user,
            name,
            scopes,
            resources,
            tenants,
            expires_in,
        } = self;
        let scopes = if scopes.is_empty() {
            BTreeSet::from([Scope::Read])
        } else {
            scopes
        };
        let mut grant = Grant::new(scopes);
        if !resources.is_empty() {
            grant = grant.only(resources);
        }
        if let Some(tenants) = tenants {
            grant = grant.within_tenants(tenants);
        }
        panel
            .scope(async || {
                let registered = panel.registered().await?;
                let tokens = registered.ai.access_tokens.as_ref().ok_or_else(|| {
                    laravel::Error::msg(
                        "the panel keeps no personal access tokens: add `.access_tokens::<AccessToken>()`",
                    )
                })?;
                let mcp = registered.mcp_settings();
                let mut pending = tokens.create(&mcp, &user, name.as_str()).grant(grant.clone());
                if let Some(lifetime) = expires_in {
                    pending = pending.expires_in(lifetime);
                }
                Ok(pending.await?.plain_text().to_owned())
            })
            .await
    }
}
