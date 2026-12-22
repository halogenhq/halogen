use std::collections::BTreeMap;
use std::fmt;
use std::sync::{Arc, Mutex, PoisonError};

use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use p256::ecdsa::signature::Signer;
use p256::ecdsa::{Signature, SigningKey};
use serde_cbor_2::Value as Cbor;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use webauthn_rs::prelude::Url;

/// A platform authenticator, such as a laptop's, with one passkey, which answers the ceremonies of a
/// panel's [`PasskeyAuthentication`](crate::accounts::PasskeyAuthentication) as the browser's
/// `navigator.credentials` does: it makes its credential with WebAuthn's `none` attestation and signs
/// its assertions once the user verified themselves, for the relying party of `APP_URL`, as the panel
/// is. It keeps the user handle that it made its passkey for, which its assertions return, so that the
/// passkey signs its user in from the login page too. Its clones share the passkey.
///
/// ```ignore
/// let laptop = FakeAuthenticator::new();
/// let created = app.get("/admin/multi-factor-authentication/passkeys/create")
///     .acting_as_past_challenge(&author)
///     .with_password_confirmed(&author)
///     .header("accept", "application/json")
///     .await;
/// app.post("/admin/multi-factor-authentication/passkeys")
///     .with_cookies_from(&created)
///     .acting_as_past_challenge(&author)
///     .with_password_confirmed(&author)
///     .json(json!({ "name": "Work laptop", "credential": laptop.create(&created.json()) }))
///     .await;
/// // At the challenge: `json!({ "provider": "passkey", "code": laptop.get(&options, 1) })`.
/// ```
#[derive(Clone)]
pub struct FakeAuthenticator {
    key: SigningKey,
    id: Vec<u8>,
    user_handle: Arc<Mutex<Option<String>>>,
}

impl fmt::Debug for FakeAuthenticator {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("FakeAuthenticator")
            .field("id", &self.id)
            .finish_non_exhaustive()
    }
}

impl Default for FakeAuthenticator {
    fn default() -> Self {
        Self::new()
    }
}

impl FakeAuthenticator {
    /// An authenticator whose passkey has a fixed P-256 key and the credential ID
    /// `halogen-fake-authenticator`.
    pub fn new() -> Self {
        Self::with_id(b"halogen-fake-authenticator")
    }

    /// An authenticator whose passkey has the credential ID `id`, for a user who registers a second
    /// one.
    pub fn with_id(id: &[u8]) -> Self {
        Self {
            key: SigningKey::from_slice(&[7; 32]).expect("a P-256 scalar"),
            id: id.to_vec(),
            user_handle: Arc::default(),
        }
    }

    /// The JSON of the credential that `navigator.credentials.create` returns for `options`, the
    /// registration's options that the panel answered.
    ///
    /// # Panics
    ///
    /// When `options` holds no challenge, or `APP_URL` has no host.
    #[track_caller]
    pub fn create(&self, options: &Value) -> String {
        let party = RelyingParty::of_app();
        let point = self.key.verifying_key().to_sec1_point(false);
        let coordinate = |value: Option<&[u8]>| Cbor::Bytes(value.expect("an uncompressed point").to_vec());
        // The credential's public key as COSE writes it: EC2, ES256, P-256, x and y.
        let public_key = Cbor::Map(BTreeMap::from([
            (Cbor::Integer(1), Cbor::Integer(2)),
            (Cbor::Integer(3), Cbor::Integer(-7)),
            (Cbor::Integer(-1), Cbor::Integer(1)),
            (Cbor::Integer(-2), coordinate(point.x().map(|x| x.as_slice()))),
            (Cbor::Integer(-3), coordinate(point.y().map(|y| y.as_slice()))),
        ]));
        let id_length = u16::try_from(self.id.len()).expect("a short credential ID");
        // The user was present and verified, and the credential's data follows, with a zero AAGUID.
        let authenticator_data = [
            party.authenticator_data(0x45, 0),
            [0; 16].to_vec(),
            id_length.to_be_bytes().to_vec(),
            self.id.clone(),
            serde_cbor_2::to_vec(&public_key).expect("the key's CBOR"),
        ]
        .concat();
        if let Some(handle) = options.pointer("/publicKey/user/id").and_then(Value::as_str) {
            *self.user_handle.lock().unwrap_or_else(PoisonError::into_inner) = Some(handle.to_owned());
        }
        let attestation = Cbor::Map(BTreeMap::from([
            (Cbor::Text("fmt".into()), Cbor::Text("none".into())),
            (Cbor::Text("attStmt".into()), Cbor::Map(BTreeMap::new())),
            (Cbor::Text("authData".into()), Cbor::Bytes(authenticator_data)),
        ]));
        json!({
            "id": URL_SAFE_NO_PAD.encode(&self.id),
            "rawId": URL_SAFE_NO_PAD.encode(&self.id),
            "type": "public-key",
            "response": {
                "attestationObject": URL_SAFE_NO_PAD.encode(serde_cbor_2::to_vec(&attestation).expect("the CBOR")),
                "clientDataJSON": URL_SAFE_NO_PAD.encode(party.client_data("webauthn.create", options)),
            },
        })
        .to_string()
    }

    /// The JSON of the assertion that `navigator.credentials.get` returns for `options`, the
    /// challenge's options, with the signature counter at `counter`, which grows with each use.
    ///
    /// # Panics
    ///
    /// When `options` holds no challenge, or `APP_URL` has no host.
    #[track_caller]
    pub fn get(&self, options: &Value, counter: u32) -> String {
        let party = RelyingParty::of_app();
        // The user was present and verified.
        let authenticator_data = party.authenticator_data(0x05, counter);
        let client_data = party.client_data("webauthn.get", options);
        let signed = [authenticator_data.as_slice(), Sha256::digest(&client_data).as_slice()].concat();
        let signature: Signature = self.key.sign(&signed);
        let user_handle = self.user_handle.lock().unwrap_or_else(PoisonError::into_inner).clone();
        json!({
            "id": URL_SAFE_NO_PAD.encode(&self.id),
            "rawId": URL_SAFE_NO_PAD.encode(&self.id),
            "type": "public-key",
            "response": {
                "authenticatorData": URL_SAFE_NO_PAD.encode(&authenticator_data),
                "clientDataJSON": URL_SAFE_NO_PAD.encode(&client_data),
                "signature": URL_SAFE_NO_PAD.encode(signature.to_der().as_bytes()),
                "userHandle": user_handle,
            },
        })
        .to_string()
    }
}

struct RelyingParty {
    id: String,
    origin: String,
}

impl RelyingParty {
    #[track_caller]
    fn of_app() -> Self {
        let url = Url::parse(&laravel::url::to("/")).unwrap_or_else(|error| panic!("`APP_URL` isn't a URL: {error}"));
        let id = url
            .host_str()
            .expect("passkeys need an `APP_URL` with a host")
            .to_owned();
        Self {
            id,
            origin: url.origin().ascii_serialization(),
        }
    }

    fn authenticator_data(&self, flags: u8, counter: u32) -> Vec<u8> {
        [
            Sha256::digest(self.id.as_bytes()).as_slice(),
            &[flags],
            &counter.to_be_bytes(),
        ]
        .concat()
    }

    #[track_caller]
    fn client_data(&self, kind: &str, options: &Value) -> Vec<u8> {
        let challenge = &options["publicKey"]["challenge"];
        assert!(
            challenge.is_string(),
            "the ceremony's options hold no challenge: {options}"
        );
        json!({ "type": kind, "challenge": challenge, "origin": self.origin, "crossOrigin": false })
            .to_string()
            .into_bytes()
    }
}

#[cfg(test)]
mod tests {
    use laravel::Application;
    use webauthn_rs::prelude::{PublicKeyCredential, RegisterPublicKeyCredential};

    use super::*;

    fn create() -> Application {
        Application::configure()
            .for_testing(env!("CARGO_MANIFEST_DIR"))
            .create()
    }

    fn options() -> Value {
        json!({ "publicKey": { "challenge": URL_SAFE_NO_PAD.encode(b"a challenge of the panel's") } })
    }

    #[laravel::test(app = create)]
    async fn a_created_credential_reads_as_webauthns_registration(_app: Application) {
        let laptop = FakeAuthenticator::with_id(b"work-laptop");
        let credential: RegisterPublicKeyCredential =
            serde_json::from_str(&laptop.create(&options())).expect("a registration's credential");
        assert_eq!(credential.raw_id, b"work-laptop");
        assert_eq!(credential.type_, "public-key");
    }

    #[laravel::test(app = create)]
    async fn an_assertion_reads_as_webauthns_and_names_the_app_as_its_origin(_app: Application) {
        let assertion: PublicKeyCredential =
            serde_json::from_str(&FakeAuthenticator::new().get(&options(), 3)).expect("an assertion");
        assert_eq!(assertion.raw_id, b"halogen-fake-authenticator");
        let client_data: Value = serde_json::from_slice(&assertion.response.client_data_json).unwrap();
        assert_eq!(client_data["type"], "webauthn.get");
        assert_eq!(client_data["origin"], RelyingParty::of_app().origin);
    }
}
