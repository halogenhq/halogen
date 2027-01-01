use std::collections::{BTreeSet, HashMap};
use std::marker::PhantomData;

use halogen::form::{Change, Check, Read, RelatedOption, RelatedValue, Save};
use halogen::import::split_list;
use laravel::db::{self, Builder, col};
use laravel::model::Model;
use serde_json::Value;
use spatie_tags::{Config, HasTags, TagModel};

use crate::types;

/// The most tags that a search finds at once.
const FOUND: u64 = 50;

/// The tags of one type of the model `M`, which a field writes and a column, an entry and a filter read: Spatie's
/// `tags` of that type, assigned in `taggables`. Under a tenant, the type is the tenant's own, `topic:Publication:3`,
/// unless the plugin shares it with `shared_type`.
///
/// ```ignore
/// Tags::<Meetup>::of_type("topic").input("topics").new_tags_for(MeetupPolicy::create_topics)
/// ```
pub struct Tags<M> {
    tag_type: Option<String>,
    model: PhantomData<fn() -> M>,
}

impl<M> Clone for Tags<M> {
    fn clone(&self) -> Self {
        Self {
            tag_type: self.tag_type.clone(),
            model: PhantomData,
        }
    }
}

impl<M: HasTags> Tags<M> {
    /// The tags of `tag_type`, such as `topic`, the only ones that a field of them attaches.
    pub fn of_type(tag_type: impl Into<String>) -> Self {
        Self::of(Some(tag_type.into()))
    }

    /// The tags without a type.
    pub fn untyped() -> Self {
        Self::of(None)
    }

    fn of(tag_type: Option<String>) -> Self {
        Self {
            tag_type,
            model: PhantomData,
        }
    }

    /// The type that the tags are stored under for the request.
    pub(crate) async fn stored_type(&self) -> Option<String> {
        let tag_type = self.tag_type.as_deref();
        types::stored(tag_type, types::is_shared(tag_type).await)
    }

    /// The tag's name for a reader in `locale`, or in the first locale that has one.
    pub(crate) fn name_of(tag: &M::Tag, locale: &str) -> String {
        let names = &<M::Tag as TagModel>::NAME.get(tag).0;
        names
            .get(locale)
            .or_else(|| names.as_object().and_then(|names| names.values().next()))
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned()
    }

    fn of_stored_type(stored: Option<&str>) -> Builder<M::Tag> {
        spatie_tags::Tags::<M::Tag>::with_type(stored)
    }

    /// The tags of this type that each of `keys` carries, in Spatie's order, by the record's key: each its key and its
    /// name.
    async fn assigned(&self, keys: &[i64], locale: &str) -> laravel::Result<HashMap<i64, Vec<(i64, String)>>> {
        let config = laravel::config().get::<Config>().cloned().unwrap_or_default();
        let owner_id = format!("{}_id", config.morph_name);
        let pairs: Vec<(i64, i64)> = db::table(config.table.as_str())
            .select([owner_id.clone(), "tag_id".to_owned()])
            .filter(col(format!("{}_type", config.morph_name)).eq(M::META.morph))
            .filter(col(owner_id).is_in(keys))
            .get::<(i64, i64)>()
            .await?;
        let ids: BTreeSet<i64> = pairs.iter().map(|(_, tag)| *tag).collect();
        let key = <M::Tag as Model>::META.key;
        let tags = Self::of_stored_type(self.stored_type().await.as_deref())
            .filter(col(key.name()).is_in(ids.into_iter().collect::<Vec<_>>()))
            .get()
            .await?;
        let mut assigned: HashMap<i64, Vec<(i64, String)>> = HashMap::new();
        for tag in &tags {
            let id = *key.get(tag);
            for (owner, _) in pairs.iter().filter(|(_, tag)| *tag == id) {
                assigned
                    .entry(*owner)
                    .or_default()
                    .push((id, Self::name_of(tag, locale)));
            }
        }
        Ok(assigned)
    }

    /// The names of the tags of this type that each of `keys` carries, in `locale`, by the record's key.
    pub(crate) async fn names(&self, keys: &[i64], locale: &str) -> laravel::Result<HashMap<i64, Vec<String>>> {
        let assigned = self.assigned(keys, locale).await?;
        Ok(assigned
            .into_iter()
            .map(|(key, tags)| (key, tags.into_iter().map(|(_, name)| name).collect()))
            .collect())
    }

    /// The names in `locale` of this type's tags whose name or slug is one of `names`, by what `names` calls them.
    async fn matching(&self, names: &[&str], locale: &str) -> laravel::Result<HashMap<String, String>> {
        let tags = spatie_tags::Tags::for_model::<M::Tag>(locale)?
            .matching_many(names, self.stored_type().await.as_deref())
            .get()
            .await?;
        let is_called = |tag: &M::Tag, name: &str| {
            [<M::Tag as TagModel>::NAME.get(tag), <M::Tag as TagModel>::SLUG.get(tag)]
                .iter()
                .any(|names| names.0.get(locale).and_then(Value::as_str) == Some(name))
        };
        Ok(names
            .iter()
            .filter_map(|name| {
                let tag = tags.iter().find(|tag| is_called(tag, name))?;
                Some(((*name).to_owned(), Self::name_of(tag, locale)))
            })
            .collect())
    }

    /// This type's first tags whose name in `locale` holds `search`, with `%` and `_` taken as letters, as `(id, name)`
    /// pairs.
    pub(crate) async fn found(&self, search: &str, locale: &str) -> laravel::Result<Vec<(String, String)>> {
        let key = <M::Tag as Model>::META.key;
        let tags = Self::of_stored_type(self.stored_type().await.as_deref())
            .filter(col(format!("{}->{locale}", <M::Tag as TagModel>::NAME.name())).contains(search))
            .limit(FOUND)
            .get()
            .await?;
        Ok(tags
            .iter()
            .map(|tag| (key.get(tag).to_string(), Self::name_of(tag, locale)))
            .collect())
    }

    /// The tags of this type among `keys`, which a form or a filter holds, as `(id, name)` pairs: none for a key of
    /// another type's tag.
    pub(crate) async fn labelled(&self, keys: &[String], locale: &str) -> laravel::Result<Vec<(String, String)>> {
        let ids: Vec<i64> = keys.iter().filter_map(|key| key.parse().ok()).collect();
        let key = <M::Tag as Model>::META.key;
        let tags = Self::of_stored_type(self.stored_type().await.as_deref())
            .filter(col(key.name()).is_in(ids))
            .get()
            .await?;
        Ok(tags
            .iter()
            .map(|tag| (key.get(tag).to_string(), Self::name_of(tag, locale)))
            .collect())
    }
}

impl<M: HasTags + Send + Sync + 'static> RelatedValue<M> for Tags<M> {
    type Value = Vec<String>;

    const SEARCHES: bool = true;
    const IMPORTS: bool = true;

    async fn load(&self, records: &[&M], read: &Read) -> laravel::Result<Vec<Vec<String>>> {
        let keys: Vec<i64> = records.iter().map(|record| *M::META.key.get(record)).collect();
        let mut names = self.names(&keys, read.locale()).await?;
        Ok(keys.iter().map(|key| names.remove(key).unwrap_or_default()).collect())
    }

    async fn search(&self, search: &str, read: &Read) -> laravel::Result<Vec<RelatedOption>> {
        let found = self.found(search, read.locale()).await?;
        Ok(found.into_iter().map(|(_, name)| option(name)).collect())
    }

    async fn labels(&self, names: &[String], read: &Read) -> laravel::Result<Vec<RelatedOption>> {
        let names: Vec<&str> = names.iter().map(String::as_str).collect();
        let matching = self.matching(&names, read.locale()).await?;
        Ok(matching.into_values().map(option).collect())
    }

    /// A name that the record holds stays its own tag, even one that has no name in the saving user's locale. Any other
    /// is the type's tag of that name or slug, or a new one.
    async fn save(&self, record: &M, names: Vec<String>, save: &Save<'_>) -> laravel::Result<Option<Change>> {
        let key = *M::META.key.get(record);
        let held = self
            .assigned(&[key], save.locale())
            .await?
            .remove(&key)
            .unwrap_or_default();
        let stored = self.stored_type().await;
        let tags = spatie_tags::Tags::for_model::<M::Tag>(save.locale())?;
        let mut ids = Vec::with_capacity(names.len());
        for name in names.iter().map(|name| name.trim()).filter(|name| !name.is_empty()) {
            ids.push(match held.iter().find(|(_, held)| held == name) {
                Some((id, _)) => *id,
                None => {
                    let tag = tags.find_or_create(name, stored.as_deref()).await?;
                    *<M::Tag as Model>::META.key.get(&tag)
                }
            });
        }
        record.taggable().sync_with_type(&ids, stored.as_deref()).await?;
        let after = self
            .names(&[key], save.locale())
            .await?
            .remove(&key)
            .unwrap_or_default();
        let before: Vec<String> = held.into_iter().map(|(_, name)| name).collect();
        if before == after {
            return Ok(None);
        }
        Change::new(before, after).map(Some)
    }

    /// Their order is the type's own, which the Tags page changes.
    fn version(&self, value: &Vec<String>) -> Value {
        let mut names = value.clone();
        names.sort();
        names.into()
    }

    /// The copy carries the source's tags of this type, which exist already, so it creates none.
    async fn replicate(&self, source: &M, copy: &M, save: &Save<'_>) -> laravel::Result<()> {
        let key = *M::META.key.get(source);
        let held = self.assigned(&[key], save.locale()).await?.remove(&key);
        let ids: Vec<i64> = held.unwrap_or_default().into_iter().map(|(id, _)| id).collect();
        copy.taggable()
            .sync_with_type(&ids, self.stored_type().await.as_deref())
            .await
    }

    /// A cell of names separated by commas, `Rust, WebAssembly`: each the name of the type's tag of that name or slug in
    /// the importing user's locale, or a new one.
    async fn import(&self, cell: &str, check: &Check<'_>) -> laravel::Result<Vec<String>> {
        let items = split_list(cell, ",");
        let mut names: Vec<&str> = Vec::new();
        for name in items.iter().map(String::as_str) {
            if !names.contains(&name) {
                names.push(name);
            }
        }
        let mut matching = self.matching(&names, check.locale()).await?;
        Ok(names
            .into_iter()
            .map(|name| matching.remove(name).unwrap_or_else(|| name.to_owned()))
            .collect())
    }
}

fn option(name: String) -> RelatedOption {
    RelatedOption::new(name.clone(), name)
}
