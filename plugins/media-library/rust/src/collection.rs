use std::fmt;
use std::marker::PhantomData;

use halogen::form::{FileRules, FileVisibility};
use laravel::model::Model;
use spatie_medialibrary::{Collection, MediaLibrary};

use crate::field::{MediaUploadLabels, MediaUploadProps};
use crate::texts::Texts;
use crate::{MediaLibraryPlugin, MediaProperty};

/// One collection of a record's media, as Spatie's [`Collection`] defines it, which a [`MediaUpload`] field writes and an
/// image column and entry show. Its MIME types and its `single_file` or `only_keep_latest` limit come from the definition, so
/// those rules live in one place: hand Spatie's library the same definition for what runs outside the field, such as
/// `media-library:regenerate`.
///
/// [`MediaUpload`]: crate::MediaUpload
pub struct MediaCollection<M> {
    pub(crate) collection: Collection,
    pub(crate) preview: Option<String>,
    max_files: Option<u32>,
    pub(crate) max_size: Option<u32>,
    visibility: Option<FileVisibility>,
    reorderable: bool,
    image_editor: bool,
    pub(crate) existing: bool,
    pub(crate) properties: Vec<MediaProperty>,
    model: PhantomData<fn() -> M>,
}

impl<M> MediaCollection<M> {
    /// The collection that `collection` defines.
    pub fn new(collection: Collection) -> Self {
        Self {
            collection,
            preview: None,
            max_files: None,
            max_size: None,
            visibility: None,
            reorderable: false,
            image_editor: false,
            existing: false,
            properties: Vec::new(),
            model: PhantomData,
        }
    }

    /// Previews each media with its `conversion` once the conversion exists, and with the original before then for an
    /// image that the browser draws.
    pub fn preview(mut self, conversion: impl Into<String>) -> Self {
        self.preview = Some(conversion.into());
        self
    }

    /// Holds at most `count` media, kept and new together, below the definition's own limit.
    pub fn max_files(mut self, count: u32) -> Self {
        self.max_files = Some(count);
        self
    }

    /// Takes files of at most `kilobytes`, which the panel's upload route checks before Spatie's own limit.
    pub fn max_size(mut self, kilobytes: u32) -> Self {
        self.max_size = Some(kilobytes);
        self
    }

    /// Serves the media at a URL that anyone may open, or only at a link that expires. Without it, a collection on
    /// the disk named `public` is public, and one on any other disk is private, as a `FileUpload`'s files are.
    pub fn visibility(mut self, visibility: FileVisibility) -> Self {
        self.visibility = Some(visibility);
        self
    }

    /// Lets the user reorder the media.
    pub fn reorderable(mut self) -> Self {
        self.reorderable = true;
        self
    }

    /// Lets the user crop an image, which the media keeps as its own manipulation of every conversion, so that the
    /// original stays whole.
    pub fn image_editor(mut self) -> Self {
        self.image_editor = true;
        self
    }

    /// Lets the user choose among the files of every record, and copies the chosen ones to this one. Only the users who
    /// may open the Media page may, as [`MediaUser`](crate::MediaUser) answers.
    pub fn existing_media(mut self) -> Self {
        self.existing = true;
        self
    }

    /// The texts that the user gives each media, such as its alternative text and its credit.
    pub fn properties(mut self, properties: impl IntoIterator<Item = MediaProperty>) -> Self {
        self.properties = properties.into_iter().collect();
        MediaProperty::declare(&self.properties);
        self
    }

    /// The texts with the languages of the request's panel.
    pub(crate) async fn texts(&self) -> laravel::Result<Texts> {
        if self.properties.is_empty() {
            return Ok(Texts::default());
        }
        let plugin = halogen::plugin::<MediaLibraryPlugin>().await?;
        Ok(plugin.texts_of(&self.properties))
    }

    pub(crate) fn name(&self) -> &str {
        &self.collection.name
    }

    pub(crate) fn visibility_setting(&self) -> Option<FileVisibility> {
        self.visibility
    }

    /// How many media the collection holds at most: the definition's limit or the field's, whichever is lower.
    pub(crate) fn limit(&self) -> Option<u32> {
        let kept = self
            .collection
            .keep_latest
            .map(|count| u32::try_from(count.get()).unwrap_or(u32::MAX));
        match (kept, self.max_files) {
            (Some(kept), Some(max)) => Some(kept.min(max)),
            (kept, max) => kept.or(max),
        }
    }

    // A collection that names types but none of an image's never draws a preview.
    fn takes_images(&self) -> bool {
        let types = &self.collection.mime_types;
        types.is_empty() || types.iter().any(|kind| kind.starts_with("image/"))
    }

    pub(crate) fn props(&self, texts: &Texts) -> MediaUploadProps {
        let limit = self.limit();
        let image = self.takes_images();
        MediaUploadProps {
            collection: self.collection.name.clone(),
            max_files: limit,
            accepted_file_types: self.collection.mime_types.clone(),
            max_size: self.max_size,
            image,
            preview: self.preview.clone(),
            reorderable: self.reorderable,
            editable: self.image_editor && image,
            // Whether the user may choose comes with each request.
            existing: false,
            properties: texts.properties(),
            languages: texts.languages(),
            labels: MediaUploadLabels::new(limit == Some(1)),
        }
    }

    pub(crate) fn rules(&self) -> FileRules {
        let types = &self.collection.mime_types;
        let mut rules = FileRules::new();
        if !types.is_empty() {
            rules = rules.accepted_file_types(types.iter().cloned());
            if types.iter().all(|kind| kind.starts_with("image/")) {
                rules = rules.image();
            }
        }
        match self.max_size {
            Some(kilobytes) => rules.max_size(kilobytes),
            None => rules,
        }
    }
}

impl<M: Model> MediaCollection<M> {
    /// The application's library, which knows this collection's definition for the record's model, so that Spatie
    /// checks a file against it, stores it on its disk and runs its conversions.
    pub(crate) async fn library(&self) -> laravel::Result<MediaLibrary> {
        let shared = laravel::resolve::<MediaLibrary>().await?;
        let mut library = MediaLibrary::clone(&shared);
        library.register_collection(M::META.morph, self.collection.clone());
        Ok(library)
    }
}

impl<M> Clone for MediaCollection<M> {
    fn clone(&self) -> Self {
        Self {
            collection: self.collection.clone(),
            preview: self.preview.clone(),
            max_files: self.max_files,
            max_size: self.max_size,
            visibility: self.visibility,
            reorderable: self.reorderable,
            image_editor: self.image_editor,
            existing: self.existing,
            properties: self.properties.clone(),
            model: PhantomData,
        }
    }
}

impl<M> fmt::Debug for MediaCollection<M> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("MediaCollection")
            .field("collection", &self.collection.name)
            .field("preview", &self.preview)
            .finish_non_exhaustive()
    }
}
