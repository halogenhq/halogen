//! Values that a request computes at most once, however many of its middleware and props ask for
//! them, such as the page of records that the list's record props share.

use std::hash::{Hash, Hasher};

/// `compute(inputs)`, computed once per request and `id`, through `laravel::once_for`: later calls
/// with an equal `id`, and the calls that run at the same time, such as props that resolve together,
/// get a clone of its result. `id` holds what tells the values apart, and `inputs` what computes
/// them, which needn't hash.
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

/// The key of a value of [`once`], which hashes as its `id`.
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
