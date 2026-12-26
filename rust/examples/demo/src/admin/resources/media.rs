use halogen::Icon;
use halogen::ai::AiAccess;
use halogen::api::ApiAccess;
use halogen::form::{FileUpload, Form, PanelLayout, TextInput};
use halogen::table::{ImageColumn, SortDirection, Sum, Table, TextColumn};

use crate::admin::navigation::Desk;
use crate::policies::ImagePolicy;
use crate::stores::{MediaFile, MediaStore};

/// The Media library: the images that writers attach to their articles, which `MediaStore` reads from
/// the rich editor's folder, with no table. Editors find the newest uploads first and the largest by
/// size, rename an image for what it shows, which its articles follow, and delete the ones that no
/// article shows. The store creates nothing, since images arrive through the editor, and an image has
/// nothing to show on a page of its own beyond its row.
#[halogen::resource(
    store = MediaStore,
    policy = ImagePolicy,
    slug = "media",
    model_label = "image",
    plural_model_label = "images",
    navigation_label = "Media",
    navigation_icon = Icon::Images,
    navigation_group = Desk::Newsroom,
    navigation_sort = 3,
    record_title_attribute = MediaFile::name,
    without_create_page,
    without_view_page
)]
impl halogen::StoreHooks for MediaResource {
    fn form(form: Form<MediaFile>) -> Form<MediaFile> {
        form.components((
            // The picture itself, which the editor of an article alone uploads and only Delete deletes.
            FileUpload::new(MediaFile::image)
                .label("Image")
                .image()
                .disk("local")
                .panel_layout(PanelLayout::Grid)
                .openable()
                .disabled()
                .without_deleting_files_with_record(),
            TextInput::new(MediaFile::name)
                .label("File name")
                .helper_text("For example, hanoi-meetup-stage.jpg")
                .required()
                .max_length(255),
        ))
    }

    fn table(table: Table<MediaFile>) -> Table<MediaFile> {
        table
            .columns((
                ImageColumn::new(MediaFile::image)
                    .decorative()
                    .disk("local")
                    .image_width(72)
                    .image_height(48)
                    .openable(),
                TextColumn::new(MediaFile::name)
                    .label("File name")
                    .sortable()
                    .searchable(),
                // In kilobytes of 1,000 bytes, as a photo is weighed for the web. An editor clearing the
                // library reads what the files that her search finds weigh together.
                TextColumn::new(MediaFile::size)
                    .divide_by(1000)
                    .numeric(1)
                    .suffix(" kB")
                    .sortable()
                    .summarize(Sum::new()),
                TextColumn::new(MediaFile::modified_at)
                    .label("Uploaded")
                    .since()
                    .sortable(),
            ))
            .default_sort(MediaFile::modified_at, SortDirection::Desc)
            .paginated([25, 50])
    }

    /// The newsletter's layout script, on an editor's personal access token, asks for each image that it
    /// places by name, since an editor may have renamed or deleted it.
    fn api() -> ApiAccess<Self> {
        ApiAccess::read()
    }

    fn ai() -> AiAccess<Self> {
        AiAccess::read()
    }
}
