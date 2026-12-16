use laravel::http::Method;
use laravel::prelude::*;

use super::is_session_read_only;

// A gate's answer `elsewhere`, such as the login page, which leads back to the URL that the user asked for once they
// pass. A prefetch, such as of a hovered row, isn't a page that they asked for.
pub(crate) fn detour(request: &Request, elsewhere: Response) -> laravel::Result<Response> {
    if let Some(url) = whole_page(request) {
        return Ok(laravel::inertia::location(url)?.into_response());
    }
    if *request.method() == Method::GET && !request.prefetch() && !is_session_read_only(request) {
        request.session()?.put("url.intended", request.full_url());
    }
    Ok(elsewhere)
}

// What a gate writes, the URL to come back to or a toast, is lost in a request that only reads the session, so a reload
// of a page's props that meets one loads this URL, its page, whole, and the gate answers that visit.
pub(crate) fn whole_page(request: &Request) -> Option<String> {
    (is_session_read_only(request) && request.header("x-inertia").is_some()).then(|| request.full_url())
}
