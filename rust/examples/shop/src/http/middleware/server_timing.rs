//#region panels/index/middleware-1
use std::time::Instant;

use laravel::http::{Next, Request, Response, middleware};

#[middleware]
pub async fn add_server_timing(request: Request, next: Next) -> Response {
    let started = Instant::now();
    let response = next.run(request).await;
    let duration = started.elapsed().as_millis();
    response.with_header("server-timing", format!("app;dur={duration}"))
}
//#endregion panels/index/middleware-1
