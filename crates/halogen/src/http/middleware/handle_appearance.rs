use laravel::http::header::{HeaderValue, VARY};
use laravel::http::{Middleware, Next};
use laravel::prelude::*;

/// The cookie that keeps the user menu's Light, Dark or System choice, which the browser writes.
pub const COOKIE: &str = "appearance";
/// The client hint of the system's color scheme, `"dark"` or `"light"`, for the System choice.
const HINT: &str = "sec-ch-prefers-color-scheme";
const DARK: &str = "halogen.dark";

/// Renders the first page dark when the `appearance` cookie says so, or when it says `system` or
/// nothing and the browser's client hint says the system is dark, so that the page paints in its
/// theme without a script in `<head>` (D30). It asks the browser for the hint on the next requests.
pub struct HandleAppearance;

impl Middleware for HandleAppearance {
    async fn handle(&self, request: Request, next: Next) -> laravel::Result<Response> {
        let dark = match request.cookie(COOKIE).as_deref() {
            Some("dark") => true,
            Some("light") => false,
            _ => request
                .header(HINT)
                .is_some_and(|hint| hint.trim_matches('"') == "dark"),
        };
        laravel::context::add_hidden(DARK, dark);
        let mut response = next.run(request).await;
        let headers = response.headers_mut();
        headers.insert("accept-ch", HeaderValue::from_static(HINT));
        // One `Vary` header, which caches and the framework's test assertions read whole, after Inertia's own.
        let vary = headers
            .get_all(VARY)
            .iter()
            .filter_map(|value| value.to_str().ok())
            .chain([HINT])
            .collect::<Vec<_>>()
            .join(", ");
        if let Ok(vary) = HeaderValue::from_str(&vary) {
            headers.insert(VARY, vary);
        }
        Ok(response)
    }
}

/// Whether the request's page renders dark.
pub fn is_dark() -> bool {
    laravel::context::get_hidden(DARK).unwrap_or(false)
}
