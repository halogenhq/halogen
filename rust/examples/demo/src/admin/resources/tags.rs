use halogen::ai::AiAccess;
use halogen::form::{Derive, Form, TextInput};
use halogen::table::{Table, TextColumn};
use halogen::{Icon, Width};

use crate::models::{PostTagPolicy, Publication, Tag};

/// The topics posts are tagged with, curated from a post, so the sidebar leaves them out. A tag is a
/// name and its hashtag, so the list creates and edits them in its modal, with no page of their own.
#[halogen::resource(
    model = Tag,
    policy = PostTagPolicy,
    model_label = "tag",
    plural_model_label = "tags",
    navigation_label = "Tags",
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
            TextInput::new(Tag::name).required().max_length(255).unique(),
            TextInput::new(Tag::handle)
                .derive_from(Tag::name, Derive::Lowercase)
                .prefix("#")
                .strip_characters([" ", "-"])
                .required()
                .max_length(255)
                .alpha_num()
                .unique(),
        ))
        .max_width(Width::Large)
    }

    /// Editors copy a handle to paste the hashtag into a social post.
    fn table(table: Table<Tag>) -> Table<Tag> {
        table.columns((
            TextColumn::new(Tag::name).sortable().searchable(),
            TextColumn::new(Tag::handle).prefix("#").copyable(),
            TextColumn::count(Tag::posts).label("Posts").sortable(),
        ))
    }

    fn ai() -> AiAccess<Self> {
        AiAccess::read()
    }
}
