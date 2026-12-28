use laravel::auth::Authenticatable;
use laravel::testing::{TestRequest, TestResponse};
use serde_json::Map;

use crate::accounts::impersonation::{IMPERSONATION, IMPERSONATOR, Impersonation};

/// Sends a request in an impersonation, as the session of a user whom another acts as holds it:
/// `app.get("/admin").acting_as(&writer).impersonated_by(&admin)`. The impersonation's
/// [`ImpersonationStarted`](crate::events::ImpersonationStarted) and
/// [`ImpersonationStopped`](crate::events::ImpersonationStopped) go through the event fake, which
/// [`assert_security_event`](super::assert_security_event) reads.
pub trait ImpersonatesUsers: super::sealed::Sealed {
    /// Seeds the session with `impersonator`'s key, as [`ImpersonateAction`](crate::action::ImpersonateAction)
    /// leaves it.
    fn impersonated_by<U: Authenticatable>(self, impersonator: &U) -> Self;
}

impl ImpersonatesUsers for TestRequest {
    #[track_caller]
    fn impersonated_by<U: Authenticatable>(self, impersonator: &U) -> Self {
        let id = serde_json::to_value(impersonator.auth_id()).expect("the user's key should serialize");
        let impersonation = Impersonation::seeded(impersonator)
            .and_then(|impersonation| Ok(serde_json::to_value(impersonation)?))
            .expect("the impersonation should serialize");
        // The session puts a dotted key in its place, beside what another seed put under `halogen`.
        self.with_session(Map::from_iter([
            (IMPERSONATOR.to_owned(), id),
            (IMPERSONATION.to_owned(), impersonation),
        ]))
    }
}

/// Asserts on an impersonation's responses.
pub trait AssertsImpersonation: super::sealed::Sealed {
    /// The signed link that a run of [`ImpersonateAction`](crate::action::ImpersonateAction) leads
    /// the browser to, where the impersonation starts.
    ///
    /// # Panics
    ///
    /// When the response leads nowhere, such as a run that the action's checks refused.
    fn impersonation_url(&self) -> String;

    /// Asserts that the session keeps `impersonator`'s key: they act as the logged-in user.
    ///
    /// # Panics
    ///
    /// When the session keeps another key, or none.
    fn assert_impersonated_by<U: Authenticatable>(&self, impersonator: &U) -> &Self;

    /// Asserts that the session keeps no impersonator's key.
    ///
    /// # Panics
    ///
    /// When it keeps one.
    fn assert_not_impersonating(&self) -> &Self;
}

impl AssertsImpersonation for TestResponse {
    #[track_caller]
    fn impersonation_url(&self) -> String {
        self.header("x-inertia-location")
            .or_else(|| self.header("location"))
            .map(str::to_owned)
            .unwrap_or_else(|| {
                panic!(
                    "expected the run to lead to the impersonation's link, but it's a {}",
                    self.status()
                )
            })
    }

    #[track_caller]
    fn assert_impersonated_by<U: Authenticatable>(&self, impersonator: &U) -> &Self {
        self.assert_session_has(IMPERSONATOR, impersonator.auth_id())
    }

    #[track_caller]
    fn assert_not_impersonating(&self) -> &Self {
        self.assert_session_missing(IMPERSONATOR)
    }
}
