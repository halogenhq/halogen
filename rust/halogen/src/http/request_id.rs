use laravel::context::{self, Context};
use laravel::http::{Request, Response};
use laravel::inertia;

const REQUEST_ID: &str = "halogen.request_id";

// Where a request has it, the panel serves its page.
pub(crate) fn keep(request: &Request) {
    if let Some(id) = request.id() {
        context::add_hidden(REQUEST_ID, id);
    }
}

pub(crate) fn current() -> Option<String> {
    Context::current().and_then(|_| context::get_hidden(REQUEST_ID))
}

// A handler's error and a prop's reach the page through here alike, before the page takes its shared props.
pub(crate) fn share_on_failure(response: Response) -> Response {
    if response.status().is_server_error()
        && let Some(id) = current()
    {
        // Fails only without Inertia's middleware, where no page follows.
        let _ = inertia::share("requestId", id);
    }
    response
}
