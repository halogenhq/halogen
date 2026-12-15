use std::hash::{Hash, Hasher};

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
