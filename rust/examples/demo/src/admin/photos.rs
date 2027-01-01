//! The magazine's side of the Media library plugin (`halogen-media-library`): the
//! meetups' photos, Spatie's media of the collection `photos`, which the community team adds to a meetup and the
//! editors keep on the Photos page of the Events desk, across both titles, since the titles share the meetups.

use halogen_media_library::spatie_medialibrary::{Collection, Conversion, MediaLibrary};
use halogen_media_library::{MediaCollection, MediaLibraryPlugin, MediaProperty, MediaUser};
use laravel::container::Registrar;
use laravel::model::Model;

use crate::admin::navigation::Desk;
use crate::models::{Meetup, User};

/// The community team sees the photos that it adds to the meetups, and the editors edit and delete them.
impl MediaUser for User {
    fn can_view_media(&self) -> bool {
        self.role.can_moderate()
    }

    fn can_manage_media(&self) -> bool {
        self.role.can_edit()
    }
}

/// A meetup's photos on the public disk, with the thumbnail that the lists and the meetup's page draw.
pub fn photos() -> Collection {
    Collection::new("photos")
        .accepts_mime_types(["image/jpeg", "image/png", "image/webp"])
        .conversion(Conversion::new("thumb").width(320))
}

/// What the event page says with each photo. A photo often comes up on the night, so neither holds its save, and the
/// editors describe the rest on the Photos page.
fn photo_texts() -> [MediaProperty; 2] {
    [MediaProperty::alternative_text(), MediaProperty::credit()]
}

/// The photos as a meetup's form, its page and its list read them: a dozen at most, in the organiser's order, each
/// cropped as the announcement needs. A photo of another meetup's night may be one of them, copied.
pub fn meetup_photos() -> MediaCollection<Meetup> {
    MediaCollection::new(photos())
        .preview("thumb")
        .max_files(12)
        .reorderable()
        .image_editor()
        .properties(photo_texts())
        .existing_media()
}

/// Hands Spatie's library the collection, for the page's Regenerate conversions and `media-library:regenerate`.
pub fn register(app: &mut Registrar) {
    let mut library = MediaLibrary::from_config(app.config());
    library.register_collection(Meetup::META.morph, photos());
    app.instance(library);
}

/// The Photos page at the Events desk, after the topics, which lists both titles' meetup photos.
pub fn plugin() -> MediaLibraryPlugin {
    MediaLibraryPlugin::default()
        .navigation_group(Desk::Events)
        .navigation_label("Photos")
        .preview("thumb")
        .properties(photo_texts())
        .across_tenants()
}
