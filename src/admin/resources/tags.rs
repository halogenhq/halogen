use halogen::Icon;
use halogen::form::{Derive, Form, TextInput};
use halogen::table::{Table, TextColumn};

use crate::models::{Tag, TagPolicy};

/// The topics posts are tagged with, curated from a post, so the sidebar leaves them out.
#[halogen::resource(
    model = Tag,
    policy = TagPolicy,
    navigation = false,
    navigation_icon = Icon::Tags,
    record_title_attribute = "name"
)]
impl TagResource {
    fn form(form: Form<Tag>) -> Form<Tag> {
        form.components((
            TextInput::new(Tag::name).required().max_length(255).unique(),
            TextInput::new(Tag::handle)
                .derive_from(Tag::name, Derive::Lowercase)
                .required()
                .alpha_num()
                .unique(),
        ))
    }

    fn table(table: Table<Tag>) -> Table<Tag> {
        table.columns((
            TextColumn::new(Tag::name).sortable().searchable(),
            TextColumn::new(Tag::handle).prefix("#"),
        ))
    }
}
