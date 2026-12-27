use std::hash::{Hash, Hasher};
use std::sync::Arc;

use laravel::context::Context;
use tokio::sync::OnceCell;

// `id` holds what tells the values apart, and `inputs` what computes them, which needn't hash.
pub(crate) async fn once<K, I, F, Fut, T>(id: K, inputs: I, compute: F) -> T
where
    K: Hash + Send + 'static,
    I: Send + 'static,
    F: FnOnce(I) -> Fut + Send + 'static,
    Fut: Future<Output = T> + Send + 'static,
    T: Clone + Send + Sync + 'static,
{
    laravel::once_for(Key { id, inputs, compute }, |key: Key<K, I, F>| {
        (key.compute)(key.inputs)
    })
    .await
}

// As `once`, for a `compute` that borrows what it reads. A failure isn't kept, so the next caller computes again.
pub(crate) async fn once_borrowed<K, T>(
    id: K,
    compute: impl Future<Output = laravel::Result<T>> + Send,
) -> laravel::Result<T>
where
    K: Hash + Send + 'static,
    T: Clone + Send + Sync + 'static,
{
    if Context::current().is_none() {
        return compute.await;
    }
    cell(id).await.get_or_try_init(|| compute).await.cloned()
}

// A job has memos of its own, so what marks a request doesn't reach the jobs that it dispatches.
pub(crate) async fn mark<K: Hash + Send + 'static>(id: K) {
    cell::<K, ()>(id).await.get_or_init(async || ()).await;
}

pub(crate) async fn is_marked<K: Hash + Send + 'static>(id: K) -> bool {
    cell::<K, ()>(id).await.initialized()
}

// The first value that the request keeps under `id` stays.
pub(crate) async fn keep<K, T>(id: K, value: T)
where
    K: Hash + Send + 'static,
    T: Send + Sync + 'static,
{
    cell::<K, T>(id).await.get_or_init(async move || value).await;
}

pub(crate) async fn kept<K, T>(id: K) -> Option<T>
where
    K: Hash + Send + 'static,
    T: Clone + Send + Sync + 'static,
{
    Context::current()?;
    cell::<K, T>(id).await.get().cloned()
}

async fn cell<K, T>(id: K) -> Arc<OnceCell<T>>
where
    K: Hash + Send + 'static,
    T: Send + Sync + 'static,
{
    laravel::once_for(id, |_| async { Arc::new(OnceCell::new()) }).await
}

struct Key<K, I, F> {
    id: K,
    inputs: I,
    compute: F,
}

impl<K: Hash, I, F> Hash for Key<K, I, F> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.id.hash(state);
    }
}
