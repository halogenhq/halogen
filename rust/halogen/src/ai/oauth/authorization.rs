// RFC 6749, section 4.1.1, with OAuth 2.1's PKCE and RFC 8707's resource.

use std::collections::BTreeMap;

use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use subtle::ConstantTimeEq;

use crate::ai::{Grant, Scope};

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct AuthorizationRequest {
    params: BTreeMap<String, String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum AuthorizationError {
    // The client or its redirect URI can't be trusted, so the page never sends the user there.
    Invalid(String),
    Redirect { error: &'static str, description: String },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct PendingAuthorization {
    pub(crate) client: String,
    pub(crate) client_id: String,
    pub(crate) redirect_uri: String,
    pub(crate) code_challenge: String,
    pub(crate) grant: Grant,
    pub(crate) resource: String,
    pub(crate) state: Option<String>,
}

pub(crate) const MALFORMED: &str = "the parameters are malformed";

impl AuthorizationRequest {
    // A parameter given twice is refused, as OAuth asks, and so is a `%` without its two digits, which form_urlencoded
    // reads as text.
    pub(crate) fn parse(query: &str) -> Result<Self, String> {
        let is_escape = |rest: &str| {
            rest.as_bytes()
                .get(..2)
                .is_some_and(|digits| digits.iter().all(u8::is_ascii_hexdigit))
        };
        if !query.split('%').skip(1).all(is_escape) {
            return Err(MALFORMED.to_owned());
        }
        let mut params = BTreeMap::new();
        for (name, value) in form_urlencoded::parse(query.as_bytes()) {
            if params.insert(name.to_string(), value.to_string()).is_some() {
                return Err(format!("the `{name}` parameter is repeated"));
            }
        }
        Ok(Self { params })
    }

    pub(crate) fn get(&self, name: &str) -> Option<&str> {
        self.params
            .get(name)
            .map(String::as_str)
            .filter(|value| !value.is_empty())
    }

    pub(crate) fn client_id(&self) -> Result<&str, AuthorizationError> {
        self.get("client_id")
            .ok_or_else(|| AuthorizationError::Invalid("the request has no `client_id`".to_owned()))
    }

    pub(crate) fn redirect_uri<'a>(&'a self, registered: &[String]) -> Result<&'a str, AuthorizationError> {
        let redirect_uri = self
            .get("redirect_uri")
            .ok_or_else(|| AuthorizationError::Invalid("the request has no `redirect_uri`".to_owned()))?;
        if registered.iter().any(|candidate| candidate == redirect_uri) {
            Ok(redirect_uri)
        } else {
            Err(AuthorizationError::Invalid(
                "the `redirect_uri` isn't one that the client registered".to_owned(),
            ))
        }
    }

    pub(crate) fn validate(
        &self,
        client: &str,
        client_id: &str,
        redirect_uri: &str,
        resources: &[String],
    ) -> Result<PendingAuthorization, AuthorizationError> {
        let redirect = |error, description: &str| AuthorizationError::Redirect {
            error,
            description: description.to_owned(),
        };
        if self.get("response_type") != Some("code") {
            return Err(redirect(
                "unsupported_response_type",
                "the server issues authorization codes alone",
            ));
        }
        let code_challenge = self
            .get("code_challenge")
            .ok_or_else(|| redirect("invalid_request", "the request has no PKCE `code_challenge`"))?;
        if self.get("code_challenge_method") != Some("S256") {
            return Err(redirect(
                "invalid_request",
                "the `code_challenge_method` must be `S256`",
            ));
        }
        if !is_pkce_value(code_challenge) {
            return Err(redirect("invalid_request", "the `code_challenge` is malformed"));
        }
        let resource = match self.get("resource") {
            None => return Err(redirect("invalid_target", "the request has no `resource`")),
            Some(asked) => {
                let asked = asked.trim_end_matches('/');
                resources.iter().find(|resource| *resource == asked).ok_or_else(|| {
                    redirect(
                        "invalid_target",
                        "the `resource` is neither this panel's MCP server nor its API at a URL that you reach",
                    )
                })?
            }
        };
        let grant = match self.get("scope") {
            None => Grant::new([Scope::Read]),
            Some(scope) => scope
                .parse::<Grant>()
                .ok()
                .filter(|grant| !grant.is_empty())
                .ok_or_else(|| redirect("invalid_scope", "the `scope` names a scope that the panel doesn't have"))?,
        };
        Ok(PendingAuthorization {
            client: client.to_owned(),
            client_id: client_id.to_owned(),
            redirect_uri: redirect_uri.to_owned(),
            code_challenge: code_challenge.to_owned(),
            grant,
            resource: resource.clone(),
            state: self.get("state").map(str::to_owned),
        })
    }
}

// RFC 7636 allows 43 to 128 unreserved characters.
fn is_pkce_value(value: &str) -> bool {
    (43..=128).contains(&value.len())
        && value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'.' | b'_' | b'~'))
}

// Compared in constant time.
pub(crate) fn verifies(challenge: &str, verifier: &str) -> bool {
    is_pkce_value(verifier)
        && bool::from(
            URL_SAFE_NO_PAD
                .encode(Sha256::digest(verifier.as_bytes()))
                .as_bytes()
                .ct_eq(challenge.as_bytes()),
        )
}

pub(crate) fn redirect_with(redirect_uri: &str, params: &[(&str, &str)]) -> String {
    let mut query = form_urlencoded::Serializer::new(String::new());
    for (name, value) in params {
        query.append_pair(name, value);
    }
    let separator = if redirect_uri.contains('?') { '&' } else { '?' };
    format!("{redirect_uri}{separator}{}", query.finish())
}

#[cfg(test)]
mod tests {
    use super::*;

    const MCP: &str = "https://forge.test/admin/mcp";
    const CHALLENGE: &str = "E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM";

    fn request(query: &str) -> AuthorizationRequest {
        AuthorizationRequest::parse(query).unwrap()
    }

    fn valid() -> String {
        format!(
            "response_type=code&client_id=c&redirect_uri=https%3A%2F%2Fclaude.ai%2Fcallback&code_challenge={CHALLENGE}\
             &code_challenge_method=S256&resource={}&state=xyz",
            MCP.replace(':', "%3A").replace('/', "%2F")
        )
    }

    #[test]
    fn a_valid_request_asks_for_read_unless_it_names_scopes() {
        let pending = request(&valid())
            .validate("01K", "c", "https://claude.ai/callback", &[MCP.to_owned()])
            .unwrap();
        assert_eq!(pending.grant, Grant::new([Scope::Read]));
        assert_eq!(pending.state.as_deref(), Some("xyz"));
        let narrowed = request(&format!("{}&scope=read%3Aposts+write%3Aposts", valid()))
            .validate("01K", "c", "https://claude.ai/callback", &[MCP.to_owned()])
            .unwrap();
        assert_eq!(narrowed.grant.to_string(), "read:posts write:posts");
    }

    #[test]
    fn a_repeated_or_malformed_parameter_is_refused() {
        let refused = |query| AuthorizationRequest::parse(query).unwrap_err();
        assert_eq!(
            refused("client_id=a&client_id=b"),
            "the `client_id` parameter is repeated"
        );
        for query in ["client_id=%zz", "client_id=%2", "client_id=100%"] {
            assert_eq!(refused(query), MALFORMED);
        }
    }

    #[test]
    fn the_redirect_uri_matches_exactly() {
        let request = request(&valid());
        assert_eq!(
            request.redirect_uri(&["https://claude.ai/callback".to_owned()]),
            Ok("https://claude.ai/callback")
        );
        assert!(
            request
                .redirect_uri(&["https://claude.ai/callback/".to_owned()])
                .is_err()
        );
        assert!(request.redirect_uri(&[]).is_err());
    }

    #[test]
    fn each_wrong_parameter_is_its_error() {
        let error =
            |query: String| match request(&query).validate("01K", "c", "https://claude.ai/callback", &[MCP.to_owned()])
            {
                Err(AuthorizationError::Redirect { error, .. }) => error,
                other => panic!("{other:?}"),
            };
        assert_eq!(
            error(valid().replace("response_type=code", "response_type=token")),
            "unsupported_response_type"
        );
        assert_eq!(error(valid().replace("S256", "plain")), "invalid_request");
        assert_eq!(error(valid().replace(CHALLENGE, "short")), "invalid_request");
        assert_eq!(
            error(valid().replace("%2Fadmin%2Fmcp", "%2Fother%2Fmcp")),
            "invalid_target"
        );
        assert_eq!(error(format!("{}&scope=offline_access", valid())), "invalid_scope");
        assert_eq!(error(format!("{}&scope=admin", valid())), "invalid_scope");
    }

    #[test]
    fn a_verifier_answers_its_s256_challenge() {
        // RFC 7636, appendix B.
        assert!(verifies(CHALLENGE, "dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk"));
        assert!(!verifies(CHALLENGE, "dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXl"));
        assert!(!verifies(CHALLENGE, "short"));
    }

    #[test]
    fn a_response_adds_its_parameters_to_the_redirect_uri() {
        assert_eq!(
            redirect_with("https://claude.ai/callback", &[("code", "a b"), ("state", "x")]),
            "https://claude.ai/callback?code=a+b&state=x"
        );
        assert_eq!(
            redirect_with("http://127.0.0.1:3000/callback?x=1", &[("error", "access_denied")]),
            "http://127.0.0.1:3000/callback?x=1&error=access_denied"
        );
    }
}
