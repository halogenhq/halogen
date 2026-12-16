use laravel::auth::RedirectIfAuthenticated;
use laravel::http::middleware::{Throttle, ValidateSignature};
use laravel::prelude::*;

use crate::http::handlers::{auth, comments, posts, style_guide, subscriptions, verification, welcome};

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);
    route.get("/style-guide", style_guide::show);
    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/login", auth::show_login);
        route.post("/login", auth::login);
    });
    route
        .get("/verify-email/{id}/{hash}", verification::verify)
        .middleware(Throttle::per_minute(6));
    route
        .get("/subscriptions/{subscriber}/confirm", subscriptions::confirm)
        .middleware(ValidateSignature);
    route
        .get("/posts/{post}/preview", posts::preview)
        .middleware(ValidateSignature);
    route
        .post("/posts/{post}/comments", comments::store)
        .middleware(Throttle::per_minute(6));
    route.get("/{publication}/posts/{slug}", posts::show);

    route.fallback(async || laravel::abort(404));
}
