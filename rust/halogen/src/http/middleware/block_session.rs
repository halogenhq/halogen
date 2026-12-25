use std::time::{Duration, Instant};

use laravel::cache::{self, Lock, LockTimeout};
use laravel::config::session::Driver;
use laravel::db::{DatabaseError, ErrorKind};
use laravel::http::header::RETRY_AFTER;
use laravel::http::{Middleware, Next, StatusCode};
use laravel::prelude::*;
use laravel::task;
use tokio::sync::oneshot;
use tokio::task::JoinHandle;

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
            let deadline = Instant::now() + self.wait;
            let held = loop {
                match Held::take(lock.clone()).await {
                    Ok(held) => break held,
                    // MySQL can refuse the lock's insert with a deadlock while another request of the session releases
                    // it: the lock isn't taken yet, so the wait goes on (U67).
                    Err(error)
                        if (error.is::<LockTimeout>() || deadlocked(&error))
                            && Instant::now() + BETWEEN_ATTEMPTS <= deadline =>
                    {
                        task::sleep(BETWEEN_ATTEMPTS).await;
                    }
                    // A response rather than the error, which the framework would report and draw as its debug page.
                    Err(error) if error.is::<LockTimeout>() => {
                        return Ok((
                            StatusCode::LOCKED,
                            [(RETRY_AFTER, RETRY_AFTER_SECONDS)],
                            error.to_string(),
                        )
                            .into_response());
                    }
                    Err(error) => return Err(error),
                }
            };
            let response = next.run(request).await;
            held.release().await?;
            Ok(response)
        })
    }
}

// The lock, until it is released or dropped. A task of its own takes and releases it, since a request that is dropped
// while the store takes the lock would release it first and leave it held until it expires.
struct Held {
    done: oneshot::Sender<()>,
    holder: JoinHandle<laravel::Result<()>>,
}

impl Held {
    async fn take(lock: Lock) -> laravel::Result<Self> {
        let (taken, held) = oneshot::channel();
        let holder = task::spawn(async move {
            lock.block(Duration::ZERO)
                .get(async || {
                    let (done, finished) = oneshot::channel();
                    if taken.send(done).is_ok() {
                        // An error is a request that was dropped.
                        let _ = finished.await;
                    }
                    Ok(())
                })
                .await
        });
        match held.await {
            Ok(done) => Ok(Self { done, holder }),
            Err(_) => Err(holder.await?.expect_err("a lock that was taken says so")),
        }
    }

    async fn release(self) -> laravel::Result<()> {
        drop(self.done);
        self.holder.await?
    }
}

fn deadlocked(error: &laravel::Error) -> bool {
    error
        .downcast_ref::<DatabaseError>()
        .and_then(DatabaseError::as_server_error)
        .is_some_and(|server| server.kind == ErrorKind::Deadlock)
}

// The ID is hashed, so that the cache never holds it.
pub(crate) fn key(id: &str) -> String {
    format!("halogen.session:{}", sha256_hex(id))
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use laravel::cache::{CacheManager, MemoryStore, Store};
    use laravel::cookie::EncryptCookies;
    use laravel::foundation::ApplicationBuilder;
    use laravel::http::MiddlewareGroup;
    use laravel::session::{Session, StartSession};
    use laravel::testing::prelude::*;
    use tokio::sync::Notify;

    use super::*;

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

    // As a database is, it takes a lock that it was asked for whether or not the request still waits.
    #[derive(Clone, Default)]
    struct Remote {
        memory: MemoryStore,
        asked: Arc<Notify>,
        taken: Arc<Notify>,
    }

    impl Store for Remote {
        async fn get(&self, key: &str) -> laravel::Result<Option<String>> {
            self.memory.get(key).await
        }

        async fn put(&self, key: &str, value: String, ttl: Duration) -> laravel::Result<()> {
            self.memory.put(key, value, ttl).await
        }

        async fn add(&self, key: &str, value: String, ttl: Duration) -> laravel::Result<bool> {
            self.memory.add(key, value, ttl).await
        }

        async fn increment(&self, key: &str, by: i64) -> laravel::Result<Option<i64>> {
            self.memory.increment(key, by).await
        }

        async fn forget(&self, key: &str) -> laravel::Result<bool> {
            self.memory.forget(key).await
        }

        async fn flush(&self) -> laravel::Result<()> {
            self.memory.flush().await
        }

        async fn acquire_lock(&self, name: &str, owner: &str, ttl: Duration) -> laravel::Result<bool> {
            let (store, name, owner) = (self.clone(), name.to_owned(), owner.to_owned());
            self.asked.notify_one();
            task::spawn(async move {
                task::sleep(50.milliseconds()).await;
                let taken = store.memory.acquire_lock(&name, &owner, ttl).await;
                store.taken.notify_one();
                taken
            })
            .await?
        }

        async fn release_lock(&self, name: &str, owner: &str) -> laravel::Result<bool> {
            self.memory.release_lock(name, owner).await
        }

        async fn lock_owner(&self, name: &str) -> laravel::Result<Option<String>> {
            self.memory.lock_owner(name).await
        }
    }

    #[tokio::test]
    async fn a_request_dropped_while_the_store_takes_its_lock_leaves_none() -> laravel::Result<()> {
        let remote = Remote::default();
        let app = configure()
            .with_env("CACHE_STORE", "remote")
            .booted({
                let remote = remote.clone();
                move |app| async move {
                    app.resolve::<CacheManager>().await?.add_store("remote", remote);
                    Ok(())
                }
            })
            .create();
        app.scope(async || {
            let first = app.get("/waits").await;
            let id = first
                .cookie(&laravel::config().session.cookie)
                .expect("the session's cookie");
            task::select! {
                _ = app.get("/waits").with_cookies_from(&first).into_future() => panic!("the request ended"),
                () = remote.asked.notified() => {}
            }
            remote.taken.notified().await;

            let lock = cache::lock(&key(&id), 10.seconds())?;
            for _ in 0..100 {
                if !lock.is_locked().await? {
                    return Ok(());
                }
                task::sleep(20.milliseconds()).await;
            }
            panic!("the lock has no holder and is still held");
        })
        .await
    }
}
