use std::collections::{BTreeSet, HashMap};
use std::marker::PhantomData;
use std::pin::Pin;
use std::sync::Arc;

use halogen::custom::CustomField;
use halogen::form::{Change, Check, Read, RelatedOption, RelatedValue, Save};
use halogen::i18n::Label;
use laravel::auth::Ability;
use laravel::db::{self, Builder, col};
use laravel::lang;
use laravel::model::Model;
use laravel::validation::InvalidInput;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use spatie_tags::{Config, HasTags, TagModel};

use crate::types;

/// A tag that a field holds: one that exists by its `id`, with its `name` in the reader's locale, or one to create by
/// its `name` alone, in the locale of the user who saves.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema, halogen::Input)]
pub struct TagChoice {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<i64>,
    pub name: String,
}

/// The tags field's component, a custom element of the plugin's module, which searches the field's type.
pub struct SpatieTagsInput;

impl CustomField for SpatieTagsInput {
    const COMPONENT: &'static str = "SpatieTagsInput";
    type Props = SpatieTagsInputProps;
    type Value = Vec<TagChoice>;
}

/// What `SpatieTagsInput` receives as `props`, which `resources/js/halogen/spatie-tags-input.schema.json` describes.
#[derive(Clone, Debug, Serialize)]
pub struct SpatieTagsInputProps {
    pub labels: SpatieTagsInputLabels,
}

/// The words that `SpatieTagsInput` shows, labels that read in each request's locale. The element fills `:name`.
#[derive(Clone, Debug, Serialize)]
pub struct SpatieTagsInputLabels {
    pub remove: Label,
    pub create: Label,
    pub empty: Label,
    pub placeholder: Label,
}

impl SpatieTagsInputProps {
    /// The plugin's words.
    pub(crate) fn new() -> Self {
        Self {
            labels: SpatieTagsInputLabels {
                remove: "Remove :name".into(),
                create: "Create “:name”".into(),
                empty: "No tags match.".into(),
                placeholder: "New tag".into(),
            },
        }
    }
}

type Allowing<'a> = Pin<Box<dyn Future<Output = laravel::Result<bool>> + Send + 'a>>;
type Creates = Arc<dyn for<'a, 'b> Fn(&'a Check<'b>) -> Allowing<'a> + Send + Sync>;

/// The most tags that a search finds at once.
const FOUND: u64 = 50;

/// The tags of one type of the model `M`, which a field writes and a column, an entry and a filter read: Spatie's
/// `tags` of that type, assigned in `taggables`. Under a tenant, the type is the tenant's own, `topic:Publication:3`,
/// unless the plugin shares it with `shared_type`.
///
/// ```ignore
/// Tags::<Meetup>::of_type("topic").creates_tags_for(MeetupPolicy::create).input("topics")
/// ```
pub struct Tags<M> {
    tag_type: Option<String>,
    creates: Option<Creates>,
    model: PhantomData<fn() -> M>,
}

impl<M> Clone for Tags<M> {
    fn clone(&self) -> Self {
        Self {
            tag_type: self.tag_type.clone(),
            creates: self.creates.clone(),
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
            creates: None,
            model: PhantomData,
        }
    }

    /// Lets the users whom `ability` allows, a policy's method such as `MeetupPolicy::create_topics`, create a tag by
    /// typing a name that the type has none of. Everyone else chooses among the tags that exist.
    pub fn creates_tags_for<U, Mk>(mut self, ability: impl Ability<U, (), Mk> + 'static) -> Self
    where
        U: Send + Sync + 'static,
    {
        self.creates = Some(Arc::new(move |check: &Check<'_>| {
            let user = check.user::<U>();
            Box::pin(async move {
                Ok(match user {
                    Some(user) => ability.check(Some(user), ()).await?.allowed(),
                    None => false,
                })
            })
        }));
        self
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

    /// The tags of this type that each of `keys` carries, in Spatie's order, by the record's key.
    pub(crate) async fn assigned(&self, keys: &[i64], locale: &str) -> laravel::Result<HashMap<i64, Vec<TagChoice>>> {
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
        let mut assigned: HashMap<i64, Vec<TagChoice>> = HashMap::new();
        for tag in &tags {
            let id = *key.get(tag);
            for (owner, _) in pairs.iter().filter(|(_, tag)| *tag == id) {
                assigned.entry(*owner).or_default().push(TagChoice {
                    id: Some(id),
                    name: Self::name_of(tag, locale),
                });
            }
        }
        Ok(assigned)
    }

    /// The names of the tags of this type that each of `keys` carries, which a column and an entry show.
    pub(crate) async fn names(&self, keys: Vec<i64>) -> laravel::Result<HashMap<i64, Vec<String>>> {
        let locale = halogen::i18n::locale();
        Ok(self
            .assigned(&keys, &locale)
            .await?
            .into_iter()
            .map(|(key, tags)| (key, tags.into_iter().map(|tag| tag.name).collect()))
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
    type Value = Vec<TagChoice>;

    const SEARCHES: bool = true;
    const IMPORTS: bool = true;

    async fn load(&self, records: &[&M], read: &Read) -> laravel::Result<Vec<Vec<TagChoice>>> {
        let keys: Vec<i64> = records.iter().map(|record| *M::META.key.get(record)).collect();
        let mut assigned = self.assigned(&keys, read.locale()).await?;
        Ok(keys
            .iter()
            .map(|key| assigned.remove(key).unwrap_or_default())
            .collect())
    }

    async fn check(&self, _record: Option<&M>, value: &Vec<TagChoice>, check: &Check<'_>) -> laravel::Result<()> {
        let mut errors = InvalidInput::new();
        let creates = match &self.creates {
            Some(creates) if value.iter().any(|tag| tag.id.is_none()) => creates(check).await?,
            _ => false,
        };
        let ids: Vec<i64> = value.iter().filter_map(|tag| tag.id).collect();
        let key = <M::Tag as Model>::META.key;
        let known: BTreeSet<i64> = Self::of_stored_type(self.stored_type().await.as_deref())
            .filter(col(key.name()).is_in(ids))
            .get()
            .await?
            .iter()
            .map(|tag| *key.get(tag))
            .collect();
        for (at, tag) in value.iter().enumerate() {
            match tag.id {
                Some(id) if !known.contains(&id) => {
                    errors.add(
                        format!("{}.{at}", check.field()),
                        lang::get!("The tag isn't one of this field's."),
                    );
                }
                None if tag.name.trim().is_empty() => {
                    errors.add(format!("{}.{at}", check.field()), lang::get!("A new tag needs a name."));
                }
                None if !creates => {
                    errors.add(
                        format!("{}.{at}", check.field()),
                        lang::get!("Choose one of the tags that exist."),
                    );
                }
                _ => {}
            }
        }
        if errors.is_empty() { Ok(()) } else { Err(errors.into()) }
    }

    async fn search(&self, search: &str, read: &Read) -> laravel::Result<Vec<RelatedOption>> {
        let found = self.found(search, read.locale()).await?;
        Ok(found.into_iter().map(RelatedOption::from).collect())
    }

    async fn labels(&self, keys: &[String], read: &Read) -> laravel::Result<Vec<RelatedOption>> {
        let labelled = self.labelled(keys, read.locale()).await?;
        Ok(labelled.into_iter().map(RelatedOption::from).collect())
    }

    async fn save(&self, record: &M, value: Vec<TagChoice>, save: &Save<'_>) -> laravel::Result<Option<Change>> {
        let key = *M::META.key.get(record);
        let before = self
            .assigned(&[key], save.locale())
            .await?
            .remove(&key)
            .unwrap_or_default();
        let stored = self.stored_type().await;
        let tags = spatie_tags::Tags::for_model::<M::Tag>(save.locale())?;
        let mut ids = Vec::with_capacity(value.len());
        for tag in &value {
            match tag.id {
                Some(id) => ids.push(id),
                None => {
                    let created = tags.find_or_create(tag.name.trim(), stored.as_deref()).await?;
                    ids.push(*<M::Tag as Model>::META.key.get(&created));
                }
            }
        }
        record.taggable().sync_with_type(&ids, stored.as_deref()).await?;
        let after = self
            .assigned(&[key], save.locale())
            .await?
            .remove(&key)
            .unwrap_or_default();
        if before == after {
            return Ok(None);
        }
        let names = |tags: &[TagChoice]| json!(tags.iter().map(|tag| tag.name.as_str()).collect::<Vec<_>>());
        Change::new(names(&before), names(&after)).map(Some)
    }

    /// The copy carries the source's tags of this type, which exist already, so it creates none.
    async fn replicate(&self, source: &M, copy: &M, save: &Save<'_>) -> laravel::Result<()> {
        let key = *M::META.key.get(source);
        let ids: Vec<i64> = self
            .assigned(&[key], save.locale())
            .await?
            .remove(&key)
            .unwrap_or_default()
            .iter()
            .filter_map(|tag| tag.id)
            .collect();
        copy.taggable()
            .sync_with_type(&ids, self.stored_type().await.as_deref())
            .await
    }

    /// A cell of names separated by commas, `Rust, WebAssembly`: each the type's tag of that name or slug in the
    /// importing user's locale, or a new tag, which the save creates for a user whom the field lets.
    async fn import(&self, cell: &str, check: &Check<'_>) -> laravel::Result<Vec<TagChoice>> {
        let mut names: Vec<&str> = Vec::new();
        for name in cell.split(',').map(str::trim).filter(|name| !name.is_empty()) {
            if !names.contains(&name) {
                names.push(name);
            }
        }
        let locale = check.locale();
        let key = <M::Tag as Model>::META.key;
        let existing = spatie_tags::Tags::for_model::<M::Tag>(locale)?
            .matching_many(&names, self.stored_type().await.as_deref())
            .get()
            .await?;
        let named = |tag: &M::Tag, name: &str| {
            [<M::Tag as TagModel>::NAME.get(tag), <M::Tag as TagModel>::SLUG.get(tag)]
                .iter()
                .any(|names| names.0.get(locale).and_then(Value::as_str) == Some(name))
        };
        Ok(names
            .into_iter()
            .map(|name| match existing.iter().find(|tag| named(tag, name)) {
                Some(tag) => TagChoice {
                    id: Some(*key.get(tag)),
                    name: Self::name_of(tag, locale),
                },
                None => TagChoice {
                    id: None,
                    name: name.to_owned(),
                },
            })
            .collect())
    }
}
