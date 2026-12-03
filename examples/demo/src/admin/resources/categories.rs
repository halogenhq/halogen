use halogen::Icon;
use halogen::form::{Derive, Form, Select, TextInput};
use halogen::table::{Table, TextColumn};

use crate::models::{Category, CategoryPolicy};

/// The magazine's sections, in a tree.
#[halogen::resource(
    model = Category,
    policy = CategoryPolicy,
    navigation_icon = Icon::Folder,
    navigation_group = "Newsroom",
    navigation_sort = 3,
    record_title_attribute = "name"
)]
impl CategoryResource {
    fn form(form: Form<Category>) -> Form<Category> {
        form.components((
            TextInput::new(Category::name).required().max_length(255),
            TextInput::new(Category::slug)
                .derive_from(Category::name, Derive::Slug)
                .required()
                .max_length(255)
                .regex("^[a-z0-9]+(?:-[a-z0-9]+)*$")
                .unique(),
            Select::relationship(Category::parent_id, Category::name)
                .label("Parent")
                .ignore_record()
                .preload(),
        ))
    }

    fn table(table: Table<Category>) -> Table<Category> {
        table.columns((
            TextColumn::new(Category::name).sortable().searchable(),
            TextColumn::new(Category::slug),
        ))
    }
}
