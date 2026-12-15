use halogen::Icon;
use halogen::form::{ColorPicker, Derive, Form, Select, TextInput};
use halogen::table::{Table, TextColumn};

use crate::admin::Department;
use crate::models::{Category, CategoryPolicy};

/// The catalog's shelves, in a tree. A category is a few fields, so the list creates and
/// edits them in its modal, with no page of their own.
#[halogen::resource(
    model = Category,
    policy = CategoryPolicy,
    simple,
    navigation_icon = Icon::FolderTree,
    navigation_group = Department::Catalog,
    navigation_sort = 2,
    record_title_attribute = Category::name
)]
impl halogen::ResourceHooks for CategoryResource {
    fn form(form: Form<Category>) -> Form<Category> {
        form.components((
            TextInput::new(Category::name).required().max_length(255),
            TextInput::new(Category::slug)
                .derive_from(Category::name, Derive::Slug)
                .required()
                .max_length(255)
                .unique(),
            ColorPicker::new(Category::color)
                .helper_text("The shelf's accent on the store."),
            Select::tree(Category::parent_id, Category::name, Category::parent_id)
                .label("Parent")
                .ignore_record(),
        ))
    }

    fn table(table: Table<Category>) -> Table<Category> {
        table.columns((
            TextColumn::new(Category::name).sortable().searchable(),
            TextColumn::relationship(Category::parent, Category::name)
                .label("Parent")
                .placeholder("Top level"),
            TextColumn::count(Category::products)
                .label("Products")
                .sortable(),
        ))
    }
}
