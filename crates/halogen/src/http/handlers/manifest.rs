use laravel::prelude::*;

use crate::Panel;
use crate::PanelId;
use crate::http::PanelUser;

/// The panel's web app manifest, `GET {panel}/manifest.webmanifest`, which a browser fetches without
/// the user's cookies, so it is the same for everyone. A panel without
/// [`manifest`](Panel::manifest) has none.
pub(crate) async fn show<U: PanelUser, I: PanelId>(panel: Inject<Panel<U, I>>) -> laravel::Result<Response> {
    if !panel.branding.has_manifest {
        return Err(laravel::abort(404));
    }
    let manifest = panel.branding.manifest(panel.brand(), &panel.path);
    let mut response = Json(manifest).into_response();
    response.headers_mut().insert(
        laravel::http::header::CONTENT_TYPE,
        laravel::http::header::HeaderValue::from_static("application/manifest+json"),
    );
    Ok(response)
}
