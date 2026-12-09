//! The metadata that MCP clients discover the panel's servers by: the protected resource's (RFC
//! 9728), which names the authorization server, and the authorization server's (RFC 8414).

use serde_json::{Value, json};

use crate::ai::{Mcp, Scope};

/// The grant type of an identity provider's assertion (RFC 7523).
pub(crate) const JWT_BEARER: &str = "urn:ietf:params:oauth:grant-type:jwt-bearer";

/// The profile of that grant that MCP's Enterprise-Managed Authorization extension names.
const ID_JAG: &str = "urn:ietf:params:oauth:grant-profile:id-jag";

/// The four scopes' wire names.
fn scopes() -> Vec<&'static str> {
    Scope::ALL.into_iter().map(Scope::as_str).collect()
}

/// The metadata of the panel's MCP server, whose URL is `resource`: the authorization server whose
/// issuer is `issuer` when the panel turned OAuth on, or none, when a client needs a personal access
/// token.
pub(crate) fn protected_resource_metadata(resource: &str, issuer: Option<&str>, name: &str) -> Value {
    json!({
        "resource": resource,
        "authorization_servers": issuer.into_iter().collect::<Vec<_>>(),
        "scopes_supported": scopes(),
        "bearer_methods_supported": ["header"],
        "resource_name": name,
    })
}

/// The metadata of the panel's authorization server, whose issuer is `issuer`, the panel's URL, and
/// whose endpoints are under it. With `enterprise`, it lists the identity provider's grant.
pub(crate) fn authorization_server_metadata(issuer: &str, mcp: &Mcp, enterprise: bool) -> Value {
    let mut grant_types = vec!["authorization_code", "refresh_token"];
    if enterprise {
        grant_types.push(JWT_BEARER);
    }
    let mut metadata = json!({
        "issuer": issuer,
        "authorization_endpoint": format!("{issuer}/oauth/authorize"),
        "token_endpoint": format!("{issuer}/oauth/token"),
        "revocation_endpoint": format!("{issuer}/oauth/revoke"),
        "scopes_supported": scopes(),
        "response_types_supported": ["code"],
        "response_modes_supported": ["query"],
        "grant_types_supported": grant_types,
        "code_challenge_methods_supported": ["S256"],
        "token_endpoint_auth_methods_supported": ["none"],
        "revocation_endpoint_auth_methods_supported": ["none"],
        "client_id_metadata_document_supported": true,
        "authorization_response_iss_parameter_supported": true,
    });
    if mcp.has_dynamic_client_registration {
        metadata["registration_endpoint"] = json!(format!("{issuer}/oauth/register"));
    }
    if enterprise {
        metadata["authorization_grant_profiles_supported"] = json!([ID_JAG]);
    }
    metadata
}

#[cfg(test)]
mod tests {
    use super::*;

    const ISSUER: &str = "https://forge.test/admin";

    #[test]
    fn a_panel_without_oauth_lists_no_authorization_server() {
        let metadata = protected_resource_metadata("https://forge.test/admin/mcp", None, "The Forge");
        assert_eq!(metadata["authorization_servers"], json!([]));
        assert_eq!(
            metadata["scopes_supported"],
            json!(["read", "write", "delete", "actions"])
        );
        assert_eq!(metadata["bearer_methods_supported"], json!(["header"]));
        let metadata = protected_resource_metadata("https://forge.test/admin/mcp", Some(ISSUER), "The Forge");
        assert_eq!(metadata["authorization_servers"], json!([ISSUER]));
    }

    #[test]
    fn the_server_s_metadata_names_its_endpoints_under_the_issuer() {
        let metadata = authorization_server_metadata(ISSUER, &Mcp::new().oauth(), false);
        assert_eq!(metadata["issuer"], ISSUER);
        assert_eq!(metadata["token_endpoint"], "https://forge.test/admin/oauth/token");
        assert_eq!(metadata["code_challenge_methods_supported"], json!(["S256"]));
        assert_eq!(metadata["client_id_metadata_document_supported"], true);
        assert_eq!(metadata["authorization_response_iss_parameter_supported"], true);
        assert!(metadata.get("registration_endpoint").is_none());
        assert_eq!(
            metadata["grant_types_supported"],
            json!(["authorization_code", "refresh_token"])
        );
        assert!(metadata.get("authorization_grant_profiles_supported").is_none());
    }

    #[test]
    fn registration_and_the_identity_provider_s_grant_are_listed_when_on() {
        let mcp = Mcp::new().oauth().dynamic_client_registration();
        let metadata = authorization_server_metadata(ISSUER, &mcp, true);
        assert_eq!(
            metadata["registration_endpoint"],
            "https://forge.test/admin/oauth/register"
        );
        assert_eq!(
            metadata["grant_types_supported"],
            json!(["authorization_code", "refresh_token", JWT_BEARER])
        );
        assert_eq!(metadata["authorization_grant_profiles_supported"], json!([ID_JAG]));
    }
}
