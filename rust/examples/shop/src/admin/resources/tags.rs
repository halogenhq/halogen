use halogen::Icon;
use halogen::form::{Derive, Form, TextInput};
use halogen::table::{Table, TextColumn};

use crate::admin::Department;
use crate::models::{Tag, TagPolicy};

/// The labels that products are tagged with. A tag is a name and its slug, so the list
/// creates and edits them in its modal, with no page of their own.
#[halogen::resource(
    model = Tag,
    policy = TagPolicy,
    simple,
    navigation_icon = Icon::Tags,
    navigation_group = Department::Catalog,
    navigation_sort = 3,
    record_title_attribute = Tag::name
)]
impl halogen::ResourceHooks for TagResource {
    fn form(form: Form<Tag>) -> Form<Tag> {
        form.components((
            TextInput::new(Tag::name)
                .required()
                .max_length(255)
                .unique(),
            TextInput::new(Tag::slug)
                .derive_from(Tag::name, Derive::Slug)
                .required()
                .max_length(255)
                .unique(),
        ))
    }

    fn table(table: Table<Tag>) -> Table<Tag> {
        table.columns((
            TextColumn::new(Tag::name).sortable().searchable(),
            TextColumn::count(Tag::products)
                .label("Products")
                .sortable(),
        ))
    }
}
