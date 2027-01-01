use laravel::auth::RedirectIfAuthenticated;
use laravel::http::middleware::{PreventRequestForgery, Throttle, ValidateSignature};
use laravel::prelude::*;

use crate::http::handlers::{auth, comments, newsletter, posts, style_guide, subscriptions, welcome};

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);
    route.get("/style-guide", style_guide::show);
    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/login", auth::show_login);
        route.post("/login", auth::login);
    });
    route
        .get("/subscriptions/{subscriber}/confirm", subscriptions::confirm)
        .middleware(ValidateSignature);
    route
        .get("/posts/{post}/preview", posts::preview)
        .middleware(ValidateSignature);
    route
        .post("/posts/{post}/comments", comments::store)
        .middleware(Throttle::per_minute(6));
    route.get("/read/{publication}/{slug}", posts::show);
    route
        .post("/webhooks/newsletter", newsletter::receive)
        .without_middleware::<PreventRequestForgery>();
}
