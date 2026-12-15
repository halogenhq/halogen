use std::time::{Duration, Instant};

use laravel::cache::{self, LockTimeout};
use laravel::config::session::Driver;
use laravel::db::{DatabaseError, ErrorKind};
use laravel::http::header::RETRY_AFTER;
use laravel::http::{Middleware, Next, StatusCode};
use laravel::prelude::*;
use sha2::{Digest, Sha256};

/// How long a session's lock lasts, and how long a request waits for it, as Laravel's `Route::block()`.
pub(crate) const DEFAULT_SECONDS: u64 = 10;

/// The seconds that a refused request is told to wait before it tries again, which the renderer waits
/// once before it sends the request again.
const RETRY_AFTER_SECONDS: &str = "1";

/// How often a waiting request tries the lock, as Laravel's `StartSession`.
const BETWEEN_ATTEMPTS: Duration = Duration::from_millis(50);

/// Runs one request of a session at a time, as Laravel's `Route::block()` and its `session.block`
/// option do: around `StartSession`, which reads the session before the request and writes the whole
/// of it back afterwards, it holds a cache lock named after the session's ID, so that a request that
/// overlaps another of its session reads what that one wrote rather than writing back a session that
/// was stale by then. A request that doesn't get the lock within the wait answers `423 Locked` with
/// `Retry-After`. A request without a session cookie has nothing to overlap, and the `cookie` driver
/// keeps the session in the cookie itself, so neither takes a lock.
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
    async fn handle(&self, request: Request, next: Next) -> laravel::Result<Response> {
        let config = laravel::config();
        let id = match config.session.driver {
            Driver::Cookie => None,
            _ => request.cookie(&config.session.cookie),
        };
        let Some(id) = id else {
            return Ok(next.run(request).await);
        };
        let lock = cache::lock(&key(&id), self.lock)?.between_attempts(BETWEEN_ATTEMPTS);
        let deadline = Instant::now() + self.wait;
        let mut pending = Some((request, next));
        loop {
            let result = lock
                .block(deadline.saturating_duration_since(Instant::now()))
                .get(async || {
                    let (request, next) = pending.take().expect("the request runs once");
                    Ok(next.run(request).await)
                })
                .await;
            match result {
                // A response rather than the error, which the framework would report and draw as its debug page.
                Err(error) if error.is::<LockTimeout>() => {
                    return Ok((
                        StatusCode::LOCKED,
                        [(RETRY_AFTER, RETRY_AFTER_SECONDS)],
                        error.to_string(),
                    )
                        .into_response());
                }
                // MySQL can refuse the lock's insert with a deadlock while another request of the session releases
                // it, before the request ran: the lock isn't taken yet, so the wait goes on (U67).
                Err(error) if pending.is_some() && deadlocked(&error) && Instant::now() < deadline => {}
                result => return result,
            }
        }
    }
}

fn deadlocked(error: &laravel::Error) -> bool {
    error
        .downcast_ref::<DatabaseError>()
        .and_then(DatabaseError::as_server_error)
        .is_some_and(|server| server.kind == ErrorKind::Deadlock)
}

/// The lock of the session `id`, which the panels share as they share the session. The ID is hashed, so
/// that the cache never holds it.
pub(crate) fn key(id: &str) -> String {
    format!("halogen.session:{}", hex::encode(Sha256::digest(id.as_bytes())))
}

#[cfg(test)]
mod tests {
    use laravel::cookie::EncryptCookies;
    use laravel::http::MiddlewareGroup;
    use laravel::session::{Session, StartSession};
    use laravel::task;
    use laravel::testing::prelude::*;

    use super::*;

    /// Counts the requests of its session, after a pause that lets another request of the session
    /// start, as a slow save does.
    async fn count(session: Session) -> laravel::Result<String> {
        let count = session.get::<u64>("count").unwrap_or(0) + 1;
        task::sleep(100.milliseconds()).await;
        session.put("count", count);
        Ok(count.to_string())
    }

    fn create() -> Application {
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
            .create()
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
}
