use laravel::http::middleware::{Throttle, ValidateSignature};
use laravel::prelude::*;

use crate::http::handlers::{posts, subscriptions, verification, welcome};

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);
    route
        .get("/verify-email/{id}/{hash}", verification::verify)
        .middleware(Throttle::per_minute(6));
    route
        .get("/subscriptions/{subscriber}/confirm", subscriptions::confirm)
        .middleware(ValidateSignature);
    route
        .get("/posts/{post}/preview", posts::preview)
        .middleware(ValidateSignature);

    route.fallback(async || laravel::abort(404));
}
