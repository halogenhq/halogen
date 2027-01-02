use laravel::http::{Layer, layer};
use tower_http::compression::CompressionLayer;
use tower_http::compression::predicate::{And, DefaultPredicate, NotForContentType, Predicate as _};

mod account_gates;
mod authenticate;
mod block_session;
mod handle_appearance;
mod handle_inertia_requests;
mod identify_tenant;
mod intended;
mod maintenance;
mod page_expired;
mod page_response;
mod read_session;
mod record_remembered_login;
mod redirect_if_authenticated;
mod request_context;
mod require_tenant_subscription;
mod run_guard;
mod session_ended;
mod set_locale;
mod share_navigation;
pub(crate) mod tab_answers;
mod version_missing;

pub(crate) use account_gates::{AccountGates, AllowRequiredSetUp, RequireRecentConfirmation, SET_UP_PATH};
pub(crate) use authenticate::{AllowGuests, Authenticate};
pub(crate) use authenticate::{deny_guest, note_denial, panel_access};
pub(crate) use block_session::BlockSession;
pub(crate) use handle_appearance::{COOKIE, SCHEME_COOKIE, appearance, is_dark};
pub(crate) use handle_inertia_requests::panel_user;
pub(crate) use handle_inertia_requests::{HandleInertiaRequests, SHARED_PROPS};
pub(crate) use identify_tenant::IdentifyTenant;
pub(crate) use intended::{detour, whole_page};
pub(crate) use maintenance::{
    KEY, Maintenance, PreventRequestsDuringMaintenance, ReportMaintenance, is_held, request_auth, request_user,
};
pub(crate) use page_response::PageResponse;
pub use read_session::is_session_read_only;
pub(crate) use read_session::{ReadSession, SessionLoaded, WriteSession};
pub(crate) use redirect_if_authenticated::RedirectIfAuthenticated;
pub(crate) use request_context::RequestContext;
pub(crate) use require_tenant_subscription::RequireTenantSubscription;
pub(crate) use run_guard::RunGuard;
pub(crate) use session_ended::{SessionEnded, unauthenticated};

// tower-http's default predicate leaves out bodies under 32 bytes, images, gRPC and event streams. A WOFF2 font is
// Brotli already.
pub(crate) fn compression() -> Layer<CompressionLayer<And<And<DefaultPredicate, NotForContentType>, NotForContentType>>>
{
    let predicate = DefaultPredicate::new()
        .and(NotForContentType::const_new("text/csv"))
        .and(NotForContentType::const_new("font/"));
    layer(CompressionLayer::new().compress_when(predicate))
}
