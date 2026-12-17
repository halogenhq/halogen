use serde::{Deserialize, Serialize};

use crate::props::{AiTenantOption, SharedProps};

/// What an AI client may do with a resource's records, as an OAuth scope names it: `read` to
/// describe, list, read and search, `write` to create and update, `delete`, and `actions` to run the
/// resource's actions. A scope narrowed to one resource adds its slug, as `read:posts`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AiScope {
    /// Describe a resource, and list, read and search its records.
    Read,
    /// Create and update records.
    Write,
    /// Delete records.
    Delete,
    /// Run the resource's actions.
    Actions,
}

/// The props of the consent page, `Halogen/OAuth/Authorize`, where a logged-in user lets a client
/// act as them at one of the panel's servers, its MCP server or its HTTP API: it names the client,
/// the server and where the client sends the user back, lists the scopes it asks for, which the
/// user may untick, and the resources and the tenants that the user may narrow them to, before
/// Allow or Deny.
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct OauthAuthorizeProps {
    /// The props that every page shares.
    #[serde(flatten)]
    pub shared: SharedProps,
    /// Where the answer posts, as `{ request, allow, scopes, resources, tenants }`.
    #[serde(default)]
    pub url: String,
    /// The pending authorization request that the answer is for, which the server takes once.
    #[serde(default)]
    pub request: String,
    /// The client that asks.
    #[serde(default)]
    pub client: OauthClientInfo,
    /// Where the client sends the user back, exactly as it registered it.
    #[serde(default)]
    pub redirect_uri: String,
    /// The scopes that the client asks for, in their order from the least to the most privileged.
    /// One that the client holds at any of the panel's servers shows as granted.
    #[serde(default)]
    pub scopes: Vec<ConsentScope>,
    /// The resources that the user may narrow the scopes to, by their slugs, all of them unless the
    /// user picks some.
    #[serde(default)]
    pub resources: Vec<ConsentResource>,
    /// The resources that the request narrowed its scopes to already, which the page starts with, or
    /// none for every resource.
    #[serde(default)]
    pub selected_resources: Vec<String>,
    /// The user's tenants, which the client works in all of, and in those that the user joins later,
    /// unless the user picks some. None in a panel without tenants.
    pub tenant_options: Option<Vec<AiTenantOption>>,
    /// The keys of the tenants that the user limited the client to before, which the page starts
    /// with, or none for a client that works wherever the user does.
    pub selected_tenants: Option<Vec<String>>,
    /// Whether the user let the client in before, at this server or another, so that the page asks
    /// only for what the client adds: a step-up.
    #[serde(default)]
    pub is_step_up: bool,
    /// The server that the client asks to act at.
    #[serde(default)]
    pub server: OauthServer,
}

/// A server of the panel that a client asks to act at.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct OauthServer {
    /// Its URL, which the token is bound to (RFC 8707).
    pub url: String,
    /// Its name, such as `HTTP API` or `MCP server of The Forge`.
    pub label: String,
}

/// The client that asks for a user's consent, from its metadata document or its registration.
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct OauthClientInfo {
    /// The client's name, such as `Claude`.
    #[serde(default)]
    pub name: String,
    /// The host of the client's ID, or of its redirect URI for a registered client, such as
    /// `claude.ai`, which the user checks the name against.
    #[serde(default)]
    pub host: String,
    /// The client's logo, when its metadata names one.
    pub logo_uri: Option<String>,
    /// The client's home page, when its metadata names one.
    pub client_uri: Option<String>,
}

/// A scope that a client asks for, as the consent page lists it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ConsentScope {
    /// The scope.
    pub scope: AiScope,
    /// What the scope lets the client do, in the user's language.
    pub label: String,
    /// Whether the user granted it to the client before, so that it stays granted.
    #[serde(default)]
    pub is_granted: bool,
}

/// A resource that the consent page offers to narrow the scopes to.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ConsentResource {
    /// The resource's slug, which a narrowed scope names, as `posts` in `read:posts`.
    pub slug: String,
    /// The resource's plural label, such as `Posts`.
    pub label: String,
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::tests::round_trip;

    #[test]
    fn a_scope_is_its_lowercase_name() {
        for (scope, name) in [
            (AiScope::Read, "read"),
            (AiScope::Write, "write"),
            (AiScope::Delete, "delete"),
            (AiScope::Actions, "actions"),
        ] {
            assert_eq!(round_trip(scope), json!(name));
        }
    }

    #[test]
    fn the_consent_page_s_props_are_camel_case() {
        let props = OauthAuthorizeProps {
            url: "/admin/oauth/authorize".to_owned(),
            request: "abc".to_owned(),
            client: OauthClientInfo {
                name: "Claude".to_owned(),
                host: "claude.ai".to_owned(),
                logo_uri: None,
                client_uri: None,
            },
            redirect_uri: "https://claude.ai/api/mcp/auth_callback".to_owned(),
            scopes: vec![ConsentScope {
                scope: AiScope::Read,
                label: "Read".to_owned(),
                is_granted: true,
            }],
            resources: vec![ConsentResource {
                slug: "posts".to_owned(),
                label: "Posts".to_owned(),
            }],
            selected_resources: vec!["posts".to_owned()],
            tenant_options: Some(vec![AiTenantOption {
                value: "1".to_owned(),
                label: "The Forge".to_owned(),
            }]),
            selected_tenants: Some(Vec::new()),
            is_step_up: true,
            server: OauthServer {
                url: "https://forge.test/admin/forge/api".to_owned(),
                label: "HTTP API of The Forge".to_owned(),
            },
            ..OauthAuthorizeProps::default()
        };
        let value = serde_json::to_value(&props).unwrap();
        assert_eq!(value["redirectUri"], "https://claude.ai/api/mcp/auth_callback");
        assert_eq!(
            value["scopes"][0],
            json!({ "scope": "read", "label": "Read", "isGranted": true })
        );
        assert_eq!(value["selectedResources"], json!(["posts"]));
        assert_eq!(value["tenantOptions"], json!([{ "value": "1", "label": "The Forge" }]));
        assert_eq!(
            value["selectedTenants"],
            json!([]),
            "a client limited to tenants that the user left"
        );
        assert_eq!(value["isStepUp"], true);
        assert_eq!(
            value["server"],
            json!({ "url": "https://forge.test/admin/forge/api", "label": "HTTP API of The Forge" })
        );
        assert_eq!(serde_json::from_value::<OauthAuthorizeProps>(value).unwrap(), props);
    }
}
