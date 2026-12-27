use std::any::TypeId;
use std::collections::{BTreeSet, HashMap};
use std::marker::PhantomData;
use std::pin::Pin;

use halogen::{AnyPanel, ErasedRecord, PanelUser, RecordLink, ResourceIdentity};
use laravel::db::col;
use laravel::feature::{AnyFlag, HasFeatures};
use laravel::model::{Column, Model};
use serde_json::Value;

use crate::state::State;
use crate::{FeatureFlags, FeatureFlagsUser};

/// The most records that a search finds at once.
pub(crate) const MOST_FOUND: u64 = 50;

pub(crate) type BoxFuture<'a, T> = Pin<Box<dyn Future<Output = laravel::Result<T>> + Send + 'a>>;

/// A model that `feature_scope` names, whose records the users `U` find.
pub(crate) trait Scope<U>: Send + Sync {
    fn model(&self) -> TypeId;

    fn name(&self) -> &'static str;

    fn takes(&self, flag: &AnyFlag) -> bool;

    fn search<'a>(&'a self, panel: &'a AnyPanel<U>, user: &'a U, text: &'a str) -> BoxFuture<'a, Vec<Holder>>;

    fn by_key<'a>(&'a self, panel: &'a AnyPanel<U>, user: &'a U, keys: Vec<String>) -> BoxFuture<'a, Vec<Holder>>;
}

/// A record that a flag is on or off for, which the user may view.
pub(crate) struct Holder {
    pub(crate) key: String,
    /// How Laravel stores the record, such as `User|42`.
    pub(crate) stored: String,
    pub(crate) link: RecordLink,
    pub(crate) record: Box<dyn Switch>,
}

/// What a flag is on or off for: a record, or the whole application.
pub(crate) trait Switch: Send + Sync {
    /// Stores `to` for it, or forgets what is stored for none.
    fn switch(&self, flag: AnyFlag, to: Option<State>) -> BoxFuture<'_, ()>;
}

impl<S: HasFeatures> Switch for S {
    fn switch(&self, flag: AnyFlag, to: Option<State>) -> BoxFuture<'_, ()> {
        Box::pin(async move {
            let features = self.features();
            match to {
                Some(State::On) => features.activate(flag).await,
                Some(_) => features.deactivate(flag).await,
                None => features.forget(flag).await,
            }
        })
    }
}

pub(crate) struct ScopeOf<M> {
    column: String,
    model: PhantomData<fn() -> M>,
}

impl<M: Model> ScopeOf<M> {
    pub(crate) fn new<T: 'static>(column: Column<M, T>) -> Self {
        Self {
            column: qualified::<M>(column.name()),
            model: PhantomData,
        }
    }
}

impl<U: PanelUser, M: Model + HasFeatures> Scope<U> for ScopeOf<M> {
    fn model(&self) -> TypeId {
        TypeId::of::<M>()
    }

    fn name(&self) -> &'static str {
        M::META.name
    }

    fn takes(&self, flag: &AnyFlag) -> bool {
        flag.is_for::<M>()
    }

    fn search<'a>(&'a self, panel: &'a AnyPanel<U>, user: &'a U, text: &'a str) -> BoxFuture<'a, Vec<Holder>> {
        Box::pin(async move {
            let mut records = panel.scoped_query::<M>(user)?;
            if !text.is_empty() {
                records = records.filter(col(&self.column).contains(text));
            }
            let found = records
                .order_by(col(&self.column).asc())
                .limit(MOST_FOUND)
                .get()
                .await?;
            viewable(panel, user, found).await
        })
    }

    fn by_key<'a>(&'a self, panel: &'a AnyPanel<U>, user: &'a U, keys: Vec<String>) -> BoxFuture<'a, Vec<Holder>> {
        Box::pin(async move {
            let keys: Vec<M::Key> = keys.into_iter().filter_map(key_of::<M>).collect();
            if keys.is_empty() {
                return Ok(Vec::new());
            }
            let found = panel
                .scoped_query::<M>(user)?
                .filter(col(qualified::<M>(M::META.key.name())).is_in(keys))
                .get()
                .await?;
            viewable(panel, user, found).await
        })
    }
}

impl<U: FeatureFlagsUser> FeatureFlags<U> {
    /// The position of the scope whose records `flag` is for.
    pub(crate) fn scope_of(&self, flag: &AnyFlag) -> Option<usize> {
        self.scopes.iter().position(|scope| scope.takes(flag))
    }

    /// The record that the picker's option names, with the position of its scope.
    pub(crate) async fn picked(&self, user: &U, option: &str) -> laravel::Result<Option<(usize, Holder)>> {
        let Some((at, key)) = option.split_once('|') else {
            return Ok(None);
        };
        let Some((at, scope)) = at.parse().ok().and_then(|at: usize| Some((at, self.scopes.get(at)?))) else {
            return Ok(None);
        };
        let panel = halogen::panel::<U>().await?;
        let found = scope.by_key(&panel, user, vec![key.to_owned()]).await?;
        Ok(found.into_iter().next().map(|holder| (at, holder)))
    }

    /// The records behind what Laravel stores that the user may view, each with the position of its scope.
    pub(crate) async fn named(&self, user: &U, stored: &[String]) -> laravel::Result<HashMap<String, (usize, Holder)>> {
        let keys: BTreeSet<&str> = stored.iter().filter_map(|text| Some(text.split_once('|')?.1)).collect();
        let panel = halogen::panel::<U>().await?;
        let mut named = HashMap::new();
        for (at, scope) in self.scopes.iter().enumerate() {
            let keys = keys.iter().map(|key| (*key).to_owned()).collect();
            for holder in scope.by_key(&panel, user, keys).await? {
                // A model may store something else than its key, and two models can share a key.
                if stored.contains(&holder.stored) {
                    named.entry(holder.stored.clone()).or_insert((at, holder));
                }
            }
        }
        Ok(named)
    }

    /// What a flag of the scope is for, as its model's resource says it.
    pub(crate) fn label(&self, panel: &AnyPanel<U>, at: usize) -> String {
        let label = resource_of(panel, self.scopes[at].model()).map(|resource| resource.model_label());
        let label = label.unwrap_or_default();
        let mut letters = label.chars();
        letters
            .next()
            .map(|first| first.to_uppercase().chain(letters).collect())
            .unwrap_or_default()
    }
}

pub(crate) fn resource_of<U: PanelUser>(panel: &AnyPanel<U>, model: TypeId) -> Option<&dyn ResourceIdentity<U>> {
    panel
        .resources()
        .find(|resource| resource.model() == model && resource.parent_model().is_none())
}

async fn viewable<U: PanelUser, M: Model + HasFeatures>(
    panel: &AnyPanel<U>,
    user: &U,
    records: Vec<M>,
) -> laravel::Result<Vec<Holder>> {
    let Some(resource) = resource_of(panel, TypeId::of::<M>()) else {
        return Ok(Vec::new());
    };
    let keys = records
        .iter()
        .map(|record| resource.record_key(&ErasedRecord::new(resource.slug(), record)))
        .collect::<laravel::Result<Vec<Value>>>()?;
    let links = halogen::record_links(user, M::META.morph, &keys).await?;
    let holders = records
        .into_iter()
        .zip(keys)
        .zip(links)
        .filter_map(|((record, key), link)| {
            Some(Holder {
                key: match key {
                    Value::String(key) => key,
                    key => key.to_string(),
                },
                stored: record.feature_key().to_string(),
                link: link?,
                record: Box::new(record),
            })
        });
    Ok(holders.collect())
}

/// Reads `text` as a key of the model. A database such as PostgreSQL compares a number with nothing else.
fn key_of<M: Model>(text: String) -> Option<M::Key> {
    serde_json::from_str(&text)
        .or_else(|_| serde_json::from_value(Value::String(text)))
        .ok()
}

fn qualified<M: Model>(column: &str) -> String {
    format!("{}.{column}", M::META.table)
}
