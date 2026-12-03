use halogen::Icon;
use halogen::action::{ActionGroup, Actions, DeleteAction, EditAction, ViewAction};
use halogen::form::{Derive, Form, Select, TextInput};
use halogen::table::{Table, TextColumn};

use crate::models::{Category, CategoryPolicy};

#[halogen::resource(model = Category, policy = CategoryPolicy, navigation_icon = Icon::Folder, navigation_group = "Content", navigation_sort = 2, record_title_attribute = "name")]
impl CategoryResource {
    fn form(form: Form<Category>) -> Form<Category> {
        form.components((
            TextInput::new(Category::name).required().max_length(255),
            TextInput::new(Category::slug)
                .derive_from(Category::name, Derive::Slug)
                .hint("Follows the name until you edit it")
                .prefix("/categories/")
                .required()
                .max_length(255)
                .regex("^[a-z0-9]+(?:-[a-z0-9]+)*$")
                .unique(),
            // A category can't be its own parent, so its edit page doesn't offer it.
            Select::relationship(Category::parent_id, Category::name)
                .label("Parent")
                .ignore_record()
                .preload(),
        ))
    }

    fn table(table: Table<Category>) -> Table<Category> {
        table
            .columns((
                TextColumn::new(Category::name).sortable().searchable(),
                TextColumn::new(Category::slug).sortable(),
            ))
            .cursor_paginate()
            .without_create_another()
    }

    /// A category shows little, so its row opens it in a modal rather than on its own page.
    fn record_actions(actions: Actions<Self>) -> Actions<Self> {
        actions.group(
            ActionGroup::new()
                .add_with::<ViewAction>(|definition| definition.in_modal())
                .add::<EditAction>()
                .add::<DeleteAction>(),
        )
    }
}
