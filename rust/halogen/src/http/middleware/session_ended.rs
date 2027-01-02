use std::marker::PhantomData;

use laravel::http::{Method, Middleware, Next, StatusCode};
use laravel::prelude::*;
use serde_json::json;

use super::read_session::is_sent_by_page;
use super::{is_held, request_user};
use crate::PanelUser;
use crate::accounts::idle;

// A write, or a reload that a page sends by itself, whose session has ended gets a `401` rather than the login page, so
// that the renderer can keep a page whose form holds what the user typed. It answers before the CSRF check, which the
// page's old token fails, and outside Inertia's middleware, whose error page would take the page's place. The routes
// that guests use leave it out, with `without_middleware`.
pub(crate) struct SessionEnded<U>(PhantomData<fn() -> U>);

impl<U> SessionEnded<U> {
    pub(crate) const fn new() -> Self {
        Self(PhantomData)
    }
}

impl<U: PanelUser> Middleware for SessionEnded<U> {
    fn handle(&self, request: Request, next: Next) -> impl Future<Output = laravel::Result<Response>> + Send {
        crate::macro_support::boxed(move || async move {
            let is_write = !matches!(*request.method(), Method::GET | Method::HEAD);
            let is_visit = request.header("x-inertia").is_some();
            let keeps_page = request.expects_json() || (is_visit && (is_write || is_sent_by_page(&request)));
            if !keeps_page || is_held(&request) || request_user::<U>(&request).await?.is_some() {
                return Ok(next.run(request).await);
            }
            Ok(unauthenticated(&request))
        })
    }
}

pub(crate) fn unauthenticated(request: &Request) -> Response {
    let mut message = json!({ "message": "Unauthenticated." });
    if idle::has_ended(request) {
        message["reason"] = json!("idle");
    }
    let response = (StatusCode::UNAUTHORIZED, Json(message)).into_response();
    // Precognition's client throws on an answer without it.
    if request.is_attempting_precognition() {
        return response.with_header("precognition", "true");
    }
    response
}
