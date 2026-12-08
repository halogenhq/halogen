use laravel::http::{Layer, layer};
use tower_http::compression::CompressionLayer;
use tower_http::compression::predicate::{And, DefaultPredicate, NotForContentType, Predicate as _};

mod authenticate;
mod ensure_multi_factor_authentication_is_enabled;
mod handle_appearance;
mod handle_inertia_requests;
mod identify_tenant;
mod page_expired;
mod redirect_if_authenticated;
mod require_multi_factor_challenge;
mod require_password_confirmation;
mod require_tenant_subscription;
mod require_verified_email;
mod set_locale;

pub use authenticate::{AllowGuests, Authenticate};
pub(crate) use authenticate::{deny_guest, note_denial, panel_access};
pub use ensure_multi_factor_authentication_is_enabled::EnsureMultiFactorAuthenticationIsEnabled;
pub(crate) use ensure_multi_factor_authentication_is_enabled::SET_UP_PATH;
pub use handle_appearance::{COOKIE, HandleAppearance, SCHEME_COOKIE, appearance, is_dark};
pub use handle_inertia_requests::HandleInertiaRequests;
pub(crate) use handle_inertia_requests::panel_user;
pub use identify_tenant::IdentifyTenant;
pub use page_expired::PageExpired;
pub use redirect_if_authenticated::RedirectIfAuthenticated;
pub use require_multi_factor_challenge::RequireMultiFactorChallenge;
pub use require_password_confirmation::RequirePasswordConfirmation;
pub use require_tenant_subscription::RequireTenantSubscription;
pub use require_verified_email::RequireVerifiedEmail;
pub use set_locale::SetLocale;

/// Compresses a response with Brotli or gzip, as the request accepts, through tower-http's
/// `CompressionLayer` (laravel-rust's middleware guide, "Tower layers"). Its default predicate
/// leaves out bodies under 32 bytes, images, gRPC and event streams; a CSV, which an export streams
/// as it reads the rows, goes out as it comes.
pub(crate) fn compression() -> Layer<CompressionLayer<And<DefaultPredicate, NotForContentType>>> {
    layer(CompressionLayer::new().compress_when(DefaultPredicate::new().and(NotForContentType::const_new("text/csv"))))
}
