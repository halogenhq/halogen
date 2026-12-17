use serde::{Deserialize, Serialize};

/// A user's AI access as one page shows it: their tokens and connected clients, with New token on
/// their own profile, and Revoke wherever the page shows it.
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct AiAccessState {
    /// The user's tokens that aren't revoked, newest first, the expired ones included.
    pub tokens: Vec<AccessTokenItem>,
    /// The AI clients that the user connected, newest first.
    pub clients: Vec<AiClientItem>,
    /// The URL of the user's tokens: New token posts to it, and Revoke deletes `{tokensUrl}/{id}`.
    /// None in a panel that keeps no personal access tokens, whose page lists no tokens.
    pub tokens_url: Option<String>,
    /// The URL of the user's connected clients, whose Revoke deletes `{clientsUrl}/{id}`. None in a
    /// panel without an OAuth server, whose page lists no clients.
    pub clients_url: Option<String>,
    /// Whether the page is the user's own, rather than a user's View page that an admin sees.
    pub is_own: bool,
    /// What New token offers: none where the page shows another user's access, or the panel keeps
    /// no personal access tokens.
    pub new_token: Option<NewAccessTokenOptions>,
    /// The panel's MCP server, which a client connects to with a token. None in a panel that serves
    /// its HTTP API alone.
    pub mcp_url: Option<String>,
}

/// A personal access token as the account page lists it, without its plain text or its hash.
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct AccessTokenItem {
    /// The token's ID, which Revoke names.
    pub id: String,
    /// The name its user gave it, such as the client it's for.
    pub name: String,
    /// What the token lets a client do.
    pub grant: AiGrantSummary,
    /// When it was created, as an RFC 3339 instant.
    pub created_at: String,
    /// When it last authenticated a request, to the minute.
    pub last_used_at: Option<String>,
    /// When it stops working.
    pub expires_at: String,
    /// Whether it stopped working already.
    #[serde(default)]
    pub is_expired: bool,
}

/// An AI client that the user connected through OAuth, or that their organization's identity
/// provider granted access, with what it may do at each of the panel's servers. Revoke takes it
/// from all of them.
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct AiClientItem {
    /// The client's ID, which Revoke names.
    pub id: String,
    /// The client's name, from its metadata.
    pub name: String,
    /// The host that the client's metadata names, such as `claude.ai`.
    pub host: Option<String>,
    /// The URL of the client's logo.
    pub logo_url: Option<String>,
    /// What the client may do at each server that it was let in, the MCP server before the API.
    pub servers: Vec<AiClientServer>,
    /// When the user, or the identity provider, first granted it access, as an RFC 3339 instant.
    pub connected_at: String,
    /// When it last called the panel.
    pub last_used_at: Option<String>,
}

/// What an AI client may do at one of the panel's servers: its MCP server or its HTTP API.
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct AiClientServer {
    /// The server's name, such as `MCP server` or `HTTP API`.
    pub label: String,
    /// What the client may do there.
    pub grant: AiGrantSummary,
    /// The identity provider that granted the access, for a connection that the organization
    /// manages, or none for the user's own consent.
    pub issuer: Option<String>,
}

/// What a credential's grant lets a client do, as a list shows it: its scopes, and the resources
/// they cover.
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct AiGrantSummary {
    /// The scopes, `read`, `write`, `delete` and `actions`, from the least to the most privileged.
    pub scopes: Vec<String>,
    /// The labels of the resources that the scopes cover, or none for every resource of the panel.
    pub resources: Option<Vec<String>>,
    /// The names of the tenants that the credential works in, or none for wherever its user works. A
    /// tenant that the user left is its key.
    pub tenants: Option<Vec<String>>,
}

/// What New token offers the user: the scopes and resources that they reach, and the lifetimes that
/// the panel allows.
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct NewAccessTokenOptions {
    /// The scopes that some resource the user reaches allows, from the least privileged: `read`
    /// alone for a user who only reads.
    pub scopes: Vec<String>,
    /// The resources that the user reaches, which the token covers all of unless the user picks some.
    pub resources: Vec<AiResourceOption>,
    /// The user's tenants, which the token works in all of, and in those that the user joins later,
    /// unless the user picks some. None in a panel without tenants.
    pub tenants: Option<Vec<AiTenantOption>>,
    /// The lifetimes that the user picks from, in days, the shortest first. Every token expires.
    pub expires_in_days: Vec<u16>,
    /// The lifetime that the modal starts on, in days.
    pub default_expires_in_days: u16,
    /// The confirm page, which a user who hasn't confirmed it's them recently passes first.
    pub confirm_url: String,
}

/// A resource that a token may be narrowed to.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct AiResourceOption {
    /// The resource's slug, which the token's scopes name.
    pub value: String,
    /// The resource's label, such as `Posts`.
    pub label: String,
}

/// A tenant of the user's that a credential may be limited to.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct AiTenantOption {
    /// The tenant's key, which the answer names.
    pub value: String,
    /// The tenant's name, such as `The Forge`.
    pub label: String,
}

/// The answer to New token, which alone holds the token's plain text: the response is
/// `Cache-Control: no-store`, and the modal shows it once.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct CreatedAccessToken {
    /// The token, which the client sends as `Authorization: Bearer ..`.
    pub plain_text: String,
    /// The token as the list shows it.
    pub token: AccessTokenItem,
    /// The panel's MCP server, which the client connects to with the token. None in a panel that
    /// serves its HTTP API alone.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mcp_url: Option<String>,
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn a_token_lists_its_grant_and_dates_without_its_secret() {
        let token = AccessTokenItem {
            id: "01KC0Z3J1T6Q9M8V7X5N4B2A0R".into(),
            name: "Claude Code".into(),
            grant: AiGrantSummary {
                scopes: vec!["read".into()],
                resources: Some(vec!["Posts".into(), "Comments".into()]),
                tenants: None,
            },
            created_at: "2026-12-09T03:00:00Z".into(),
            last_used_at: None,
            expires_at: "2027-01-08T03:00:00Z".into(),
            is_expired: false,
        };
        assert_eq!(
            serde_json::to_value(&token).unwrap(),
            json!({
                "id": "01KC0Z3J1T6Q9M8V7X5N4B2A0R",
                "name": "Claude Code",
                "grant": { "scopes": ["read"], "resources": ["Posts", "Comments"] },
                "createdAt": "2026-12-09T03:00:00Z",
                "expiresAt": "2027-01-08T03:00:00Z",
                "isExpired": false,
            })
        );
    }
}
