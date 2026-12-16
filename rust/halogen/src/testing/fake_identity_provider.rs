use std::fmt;

use jsonwebtoken::jwk::Jwk;
use jsonwebtoken::{Algorithm, EncodingKey, Header};
use p256::elliptic_curve::Generate;
use p256::pkcs8::EncodePrivateKey;
use serde_json::{Value, json};

/// An organization's identity provider for the tests of enterprise-managed authorization
/// ([`halogen::ai::oauth::enterprise`](crate::ai::oauth::enterprise)): it signs ID-JAGs with an ES256
/// key that it generates, and gives its JWK set, which a test serves at the JWK set URI that the
/// panel trusts with the framework's HTTP fake.
///
/// ```ignore
/// let idp = FakeIdentityProvider::new("https://acme.okta.example", "acme-2026");
/// let http = client::fake().with(JWKS_URI, idp.jwk_set()).prevent_stray_requests();
/// let assertion = idp.id_jag(json!({
///     "sub": "00u-minh", "email": minh.email, "email_verified": true, "aud": .., "exp": ..
/// }));
/// ```
pub struct FakeIdentityProvider {
    issuer: String,
    key: EncodingKey,
    jwk: Jwk,
}

impl fmt::Debug for FakeIdentityProvider {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("FakeIdentityProvider")
            .field("issuer", &self.issuer)
            .field("kid", &self.jwk.common.key_id)
            .finish_non_exhaustive()
    }
}

impl FakeIdentityProvider {
    /// The identity provider `issuer`, whose key, which it generates, has the ID `kid` in its JWK set.
    pub fn new(issuer: impl Into<String>, kid: impl Into<String>) -> Self {
        let secret = p256::SecretKey::generate();
        let der = secret.to_pkcs8_der().expect("a P-256 key's PKCS #8 document");
        let key = EncodingKey::from_ec_der(der.as_bytes());
        let mut jwk = Jwk::from_encoding_key(&key, Algorithm::ES256).expect("an ES256 key's JWK");
        jwk.common.key_id = Some(kid.into());
        Self {
            issuer: issuer.into(),
            key,
            jwk,
        }
    }

    /// The JWK set that the identity provider serves at its JWK set URI: `{ "keys": [..] }`.
    pub fn jwk_set(&self) -> Value {
        json!({ "keys": [self.jwk] })
    }

    /// An ID-JAG of `claims`, an object such as `{ "jti", "sub", "email", "aud", "resource",
    /// "client_id", "exp", "iat", "scope" }`, signed with ES256, typed `oauth-id-jag+jwt` and named
    /// by the key's ID. Its `iss` is the identity provider's, unless `claims` gives one.
    ///
    /// # Panics
    ///
    /// When `claims` isn't an object.
    #[track_caller]
    pub fn id_jag(&self, mut claims: Value) -> String {
        let Some(object) = claims.as_object_mut() else {
            panic!("an ID-JAG's claims are an object, not {claims}");
        };
        object
            .entry("iss")
            .or_insert_with(|| Value::String(self.issuer.clone()));
        let mut header = Header::new(Algorithm::ES256);
        header.typ = Some("oauth-id-jag+jwt".to_owned());
        header.kid = self.jwk.common.key_id.clone();
        jsonwebtoken::encode(&header, &claims, &self.key).expect("the ID-JAG signs")
    }
}

#[cfg(test)]
mod tests {
    use jsonwebtoken::jwk::JwkSet;
    use jsonwebtoken::{DecodingKey, Validation};

    use super::*;

    #[test]
    fn an_id_jag_verifies_against_the_jwk_set_as_the_issuers() {
        let idp = FakeIdentityProvider::new("https://acme.idp.example", "acme-2026");
        let token = idp.id_jag(json!({
            "sub": "00u-minh",
            "aud": "https://forge.test/admin",
            "exp": 4_000_000_000_u64,
        }));

        let header = jsonwebtoken::decode_header(&token).unwrap();
        assert_eq!(header.typ.as_deref(), Some("oauth-id-jag+jwt"));
        assert_eq!(header.kid.as_deref(), Some("acme-2026"));
        let keys: JwkSet = serde_json::from_value(idp.jwk_set()).unwrap();
        let key = DecodingKey::from_jwk(keys.find("acme-2026").expect("the key")).unwrap();
        let mut validation = Validation::new(Algorithm::ES256);
        validation.set_audience(&["https://forge.test/admin"]);
        validation.set_issuer(&["https://acme.idp.example"]);
        let claims = jsonwebtoken::decode::<Value>(&token, &key, &validation).unwrap().claims;
        assert_eq!(claims["sub"], "00u-minh");
    }

    #[test]
    fn an_id_jag_keeps_the_issuer_that_its_claims_give() {
        let idp = FakeIdentityProvider::new("https://acme.idp.example", "acme-2026");
        let token = idp.id_jag(json!({ "iss": "https://other.idp.example", "exp": 4_000_000_000_u64 }));
        let claims = jsonwebtoken::dangerous::insecure_decode_claims::<Value>(&token).unwrap();
        assert_eq!(claims["iss"], "https://other.idp.example");
    }
}
