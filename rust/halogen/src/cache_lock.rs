use std::time::Duration;

use laravel::cache::{self, Lock, LockTimeout};
use laravel::db::{DatabaseError, ErrorKind};
use laravel::task;
use tokio::sync::oneshot;
use tokio::task::JoinHandle;
use tokio::time::Instant;

// The framework's own.
const BETWEEN_ATTEMPTS: Duration = Duration::from_millis(250);

/// Runs `work` while it holds the lock `name`, which it waits `seconds` for and holds that long at most. A lock that
/// has to outlast the commit of a dropped caller's transaction takes the framework's `block`, which waits for it.
pub(crate) async fn locked<T, F, Fut>(name: &str, seconds: i64, work: F) -> laravel::Result<T>
where
    F: FnOnce() -> Fut,
    Fut: Future<Output = laravel::Result<T>>,
{
    let time = Duration::from_secs(seconds.unsigned_abs());
    let held = Held::take(&cache::lock(name, time)?, time, BETWEEN_ATTEMPTS).await?;
    let worked = work().await;
    let released = held.release().await;
    let value = worked?;
    released?;
    Ok(value)
}

/// A cache lock until it is released or dropped. A task of its own takes and releases it, since a request that is
/// dropped while the store takes the lock would release it first and leave it held until it expires.
pub(crate) struct Held {
    done: oneshot::Sender<()>,
    holder: JoinHandle<laravel::Result<()>>,
}

impl Held {
    pub(crate) async fn take(lock: &Lock, wait: Duration, between_attempts: Duration) -> laravel::Result<Self> {
        let deadline = Instant::now() + wait;
        loop {
            match Self::attempt(lock.clone()).await {
                // MySQL can refuse the lock's insert with a deadlock while another request releases it: the lock isn't
                // taken yet, so the wait goes on (U67).
                Err(error)
                    if (error.is::<LockTimeout>() || deadlocked(&error))
                        && Instant::now() + between_attempts <= deadline =>
                {
                    task::sleep(between_attempts).await;
                }
                taken => return taken,
            }
        }
    }

    async fn attempt(lock: Lock) -> laravel::Result<Self> {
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

    pub(crate) async fn release(self) -> laravel::Result<()> {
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

#[cfg(test)]
pub(crate) mod tests {
    use std::sync::Arc;

    use laravel::cache::{CacheManager, MemoryStore, Store};
    use laravel::foundation::ApplicationBuilder;
    use laravel::prelude::*;
    use tokio::sync::Notify;

    use super::*;

    // As a database is, it takes a lock that it was asked for whether or not the request still waits.
    #[derive(Clone, Default)]
    pub(crate) struct Remote {
        memory: MemoryStore,
        pub(crate) asked: Arc<Notify>,
        pub(crate) taken: Arc<Notify>,
    }

    impl Remote {
        pub(crate) fn serve(&self, app: ApplicationBuilder) -> Application {
            let remote = self.clone();
            app.with_env("CACHE_STORE", "remote")
                .booted(move |app| async move {
                    app.resolve::<CacheManager>().await?.add_store("remote", remote);
                    Ok(())
                })
                .create()
        }

        // Whether the lock `name` is free soon after the store took it.
        pub(crate) async fn frees(&self, name: &str) -> laravel::Result<bool> {
            self.taken.notified().await;
            let lock = cache::lock(name, 10.seconds())?;
            for _ in 0..100 {
                if !lock.is_locked().await? {
                    return Ok(true);
                }
                task::sleep(20.milliseconds()).await;
            }
            Ok(false)
        }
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
    async fn work_dropped_while_the_store_takes_its_lock_leaves_none() -> laravel::Result<()> {
        let remote = Remote::default();
        let app = remote.serve(Application::configure().for_testing(env!("CARGO_MANIFEST_DIR")));
        app.scope(async || {
            task::select! {
                _ = locked("turn", 10, async || Ok(())) => panic!("the store answered"),
                () = remote.asked.notified() => {}
            }
            assert!(remote.frees("turn").await?, "the lock has no holder and is still held");
            Ok(())
        })
        .await
    }
}
