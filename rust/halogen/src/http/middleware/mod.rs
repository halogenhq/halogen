use laravel::http::{Layer, layer};
use tower_http::compression::CompressionLayer;
use tower_http::compression::predicate::{And, DefaultPredicate, NotForContentType, Predicate as _};

mod authenticate;
mod block_session;
mod ensure_multi_factor_authentication_is_enabled;
mod handle_appearance;
mod handle_inertia_requests;
mod identify_tenant;
mod intended;
mod maintenance;
mod page_expired;
mod read_session;
mod record_remembered_login;
mod redirect_if_authenticated;
mod require_multi_factor_challenge;
mod require_password_confirmation;
mod require_tenant_subscription;
mod require_verified_email;
mod session_ended;
mod set_locale;
mod share_navigation;

pub(crate) use authenticate::{AllowGuests, Authenticate};
pub(crate) use authenticate::{deny_guest, note_denial, panel_access};
pub(crate) use block_session::BlockSession;
pub(crate) use ensure_multi_factor_authentication_is_enabled::EnsureMultiFactorAuthenticationIsEnabled;
pub(crate) use ensure_multi_factor_authentication_is_enabled::SET_UP_PATH;
pub(crate) use handle_appearance::{COOKIE, HandleAppearance, SCHEME_COOKIE, appearance, is_dark};
pub(crate) use handle_inertia_requests::panel_user;
pub(crate) use handle_inertia_requests::{HandleInertiaRequests, SHARED_PROPS};
pub(crate) use identify_tenant::IdentifyTenant;
pub(crate) use intended::{detour, whole_page};
pub(crate) use maintenance::{
    KEY, Maintenance, PreventRequestsDuringMaintenance, RenderMaintenance, ReportMaintenance, is_held, request_user,
};
pub(crate) use page_expired::PageExpired;
pub use read_session::is_session_read_only;
pub(crate) use read_session::{ReadSession, SessionLoaded, WriteSession};
pub(crate) use record_remembered_login::RecordRememberedLogin;
pub(crate) use redirect_if_authenticated::RedirectIfAuthenticated;
pub(crate) use require_multi_factor_challenge::RequireMultiFactorChallenge;
pub(crate) use require_password_confirmation::{
    AllowRequiredSetUp, RequirePasswordConfirmation, RequireRecentConfirmation,
};
pub(crate) use require_tenant_subscription::RequireTenantSubscription;
pub(crate) use require_verified_email::RequireVerifiedEmail;
pub(crate) use session_ended::{SessionEnded, unauthenticated};
pub(crate) use set_locale::SetLocale;
pub(crate) use share_navigation::ShareNavigation;

// tower-http's default predicate leaves out bodies under 32 bytes, images, gRPC and event streams. A WOFF2 font is
// Brotli already.
pub(crate) fn compression() -> Layer<CompressionLayer<And<And<DefaultPredicate, NotForContentType>, NotForContentType>>>
{
    let predicate = DefaultPredicate::new()
        .and(NotForContentType::const_new("text/csv"))
        .and(NotForContentType::const_new("font/"));
    layer(CompressionLayer::new().compress_when(predicate))
}
