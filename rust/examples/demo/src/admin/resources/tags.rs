use halogen::Icon;
use halogen::form::{Derive, Form, TextInput};
use halogen::table::{Table, TextColumn};

use crate::admin::newsroom::Newsroom;
use crate::models::{PostTagPolicy, Publication, Tag};

/// The topics posts are tagged with, curated from a post, so the sidebar leaves them out. A tag is a
/// name and its hashtag, so the list creates and edits them in its modal, with no page of their own.
#[halogen::resource(
    model = Tag,
    policy = PostTagPolicy,
    model_label = Newsroom::TagsModel,
    plural_model_label = Newsroom::TagsPlural,
    navigation_label = Newsroom::TagsNavigation,
    tenant = Publication,
    tenant_ownership_relationship = Tag::publication_id,
    simple,
    navigation = false,
    navigation_icon = Icon::Tags,
    record_title_attribute = Tag::name
)]
impl halogen::ResourceHooks for TagResource {
    fn form(form: Form<Tag>) -> Form<Tag> {
        form.components((
            TextInput::new(Tag::name)
                .label(Newsroom::TagName)
                .required()
                .max_length(255)
                .unique(),
            TextInput::new(Tag::handle)
                .label(Newsroom::TagHandle)
                .derive_from(Tag::name, Derive::Lowercase)
                .prefix("#")
                .required()
                .max_length(255)
                .alpha_num()
                .unique(),
        ))
    }

    /// Editors copy a handle to paste the hashtag into a social post.
    fn table(table: Table<Tag>) -> Table<Tag> {
        table.columns((
            TextColumn::new(Tag::name)
                .label(Newsroom::TagName)
                .sortable()
                .searchable(),
            TextColumn::new(Tag::handle)
                .label(Newsroom::TagHandle)
                .prefix("#")
                .copyable(),
            TextColumn::count(Tag::posts).label(Newsroom::TagPosts).sortable(),
        ))
    }
}
