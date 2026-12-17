use halogen::custom::{CustomField, HostField};
use halogen::entries::TextEntry;
use halogen::table::{Loaded, TextColumn};
use spatie_tags::HasTags;

use crate::{SpatieTagsInput, TagChoice, Tags};

impl<M: HasTags + Send + Sync + 'static> Tags<M> {
    /// The field that writes these tags, under `name`, with every setter of a field.
    pub fn input(self, name: &'static str) -> HostField<M, Vec<TagChoice>> {
        SpatieTagsInput::related(name, (), self)
    }

    /// A column of the names of these tags that each record carries, as badges in the reader's locale, read for a
    /// page's records at once, under `name`, which also gives its label.
    pub fn column(&self, name: &'static str) -> TextColumn<M, Vec<String>, Loaded> {
        let tags = self.clone();
        TextColumn::loaded(
            name,
            |record: &M| *M::META.key.get(record),
            move |keys| {
                let tags = tags.clone();
                async move { tags.names(keys).await }
            },
        )
        .badge()
    }

    /// An entry of the names of these tags that the record carries, as badges in the reader's locale, under `name`.
    pub fn entry(&self, name: &'static str) -> TextEntry<M, Vec<String>, Loaded> {
        let tags = self.clone();
        TextEntry::loaded(
            name,
            |record: &M| *M::META.key.get(record),
            move |keys| {
                let tags = tags.clone();
                async move { tags.names(keys).await }
            },
        )
        .badge()
    }
}
