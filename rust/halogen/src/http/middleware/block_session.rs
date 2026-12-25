use std::time::Duration;

use laravel::cache::{self, LockTimeout};
use laravel::config::session::Driver;
use laravel::http::header::RETRY_AFTER;
use laravel::http::{Middleware, Next, StatusCode};
use laravel::prelude::*;

use crate::cache_lock::Held;
use crate::hash::sha256_hex;

// As Laravel's `Route::block()`.
pub(crate) const DEFAULT_SECONDS: u64 = 10;

const RETRY_AFTER_SECONDS: &str = "1";

// As Laravel's `StartSession`.
const BETWEEN_ATTEMPTS: Duration = Duration::from_millis(50);

// `StartSession` reads the session before the request and writes the whole of it back afterwards, so a write that
// overlapped another would write back a stale one.
#[derive(Clone, Copy)]
pub(crate) struct BlockSession {
    pub(crate) lock: Duration,
    pub(crate) wait: Duration,
}

impl Default for BlockSession {
    fn default() -> Self {
        Self {
            lock: Duration::from_secs(DEFAULT_SECONDS),
            wait: Duration::from_secs(DEFAULT_SECONDS),
        }
    }
}

impl Middleware for BlockSession {
    fn handle(&self, request: Request, next: Next) -> impl Future<Output = laravel::Result<Response>> + Send {
        crate::macro_support::boxed(move || async move {
            let config = laravel::config();
            let id = match config.session.driver {
                Driver::Cookie => None,
                _ => request.cookie(&config.session.cookie),
            };
            let Some(id) = id else {
                return Ok(next.run(request).await);
            };
            let lock = cache::lock(&key(&id), self.lock)?;
            let held = match Held::take(&lock, self.wait, BETWEEN_ATTEMPTS).await {
                // A response rather than the error, which the framework would report and draw as its debug page.
                Err(error) if error.is::<LockTimeout>() => {
                    return Ok((
                        StatusCode::LOCKED,
                        [(RETRY_AFTER, RETRY_AFTER_SECONDS)],
                        error.to_string(),
                    )
                        .into_response());
                }
                held => held?,
            };
            let response = next.run(request).await;
            held.release().await?;
            Ok(response)
        })
    }
}

// The ID is hashed, so that the cache never holds it.
pub(crate) fn key(id: &str) -> String {
    format!("halogen.session:{}", sha256_hex(id))
}

#[cfg(test)]
mod tests {
    use laravel::cookie::EncryptCookies;
    use laravel::foundation::ApplicationBuilder;
    use laravel::http::MiddlewareGroup;
    use laravel::session::{Session, StartSession};
    use laravel::task;
    use laravel::testing::prelude::*;

    use super::*;
    use crate::cache_lock::tests::Remote;

    async fn count(session: Session) -> laravel::Result<String> {
        let count = session.get::<u64>("count").unwrap_or(0) + 1;
        task::sleep(100.milliseconds()).await;
        session.put("count", count);
        Ok(count.to_string())
    }

    fn create() -> Application {
        configure().create()
    }

    fn configure() -> ApplicationBuilder {
        Application::configure()
            .for_testing(env!("CARGO_MANIFEST_DIR"))
            .with_routing(|routing, _| {
                routing.routes(|route| {
                    route.get("/count", count).middleware(
                        MiddlewareGroup::new()
                            .with(EncryptCookies::default())
                            .with(BlockSession {
                                lock: Duration::from_secs(DEFAULT_SECONDS),
                                wait: Duration::ZERO,
                            })
                            .with(StartSession),
                    );
                    route.get("/waits", count).middleware(
                        MiddlewareGroup::new()
                            .with(EncryptCookies::default())
                            .with(BlockSession::default())
                            .with(StartSession),
                    );
                });
            })
    }

    #[laravel::test(app = create)]
    async fn a_request_of_a_session_whose_lock_is_held_answers_423_with_retry_after(
        app: Application,
    ) -> laravel::Result<()> {
        let first = app.get("/count").await;
        first.assert_ok().assert_see("1");
        let id = first
            .cookie(&laravel::config().session.cookie)
            .expect("the session's cookie");
        let held = cache::lock(&key(&id), 10.seconds())?;
        assert!(held.acquire().await?, "the test holds the session's lock");

        let refused = app.get("/count").with_cookies_from(&first).await;
        refused.assert_status(423).assert_header("retry-after", "1");
        app.get("/count").await.assert_ok().assert_see("1");

        held.release().await?;
        app.get("/count")
            .with_cookies_from(&first)
            .await
            .assert_ok()
            .assert_see("2");
        Ok(())
    }

    #[laravel::test(app = create)]
    async fn two_overlapping_requests_of_one_session_keep_both_writes(app: Application) {
        let first = app.get("/waits").await;
        first.assert_ok().assert_see("1");
        let (one, two) = task::join!(
            app.get("/waits").with_cookies_from(&first).into_future(),
            app.get("/waits").with_cookies_from(&first).into_future(),
        );
        let mut counts = [one.text(), two.text()];
        counts.sort();
        assert_eq!(counts, ["2", "3"], "the second request read what the first wrote");
        app.get("/waits").with_cookies_from(&first).await.assert_see("4");
    }

    #[tokio::test]
    async fn a_request_dropped_while_the_store_takes_its_lock_leaves_none() -> laravel::Result<()> {
        let remote = Remote::default();
        let app = remote.serve(configure());
        app.scope(async || {
            let first = app.get("/waits").await;
            let id = first
                .cookie(&laravel::config().session.cookie)
                .expect("the session's cookie");
            task::select! {
                _ = app.get("/waits").with_cookies_from(&first).into_future() => panic!("the request ended"),
                () = remote.asked.notified() => {}
            }
            assert!(
                remote.frees(&key(&id)).await?,
                "the lock has no holder and is still held"
            );
            Ok(())
        })
        .await
    }
}
