//! Misuse that fails at boot, which the domain must not model, so each fixture is a resource of this
//! test: an empty label, a slug that the panel or another resource has, a nullable cursor sort, and
//! a modal relationship select that the form doesn't have.

use app::models::{Category, CategoryPolicy, User};
use halogen::action::Actions;
use halogen::form::{Form, Select, TextInput};
use halogen::table::{Table, TextColumn};
use halogen::{Action, ActionDefinition, ActionResult, Input, Panel, any_user};
use laravel::auth::Access;
use serde::{Deserialize, Serialize};

#[halogen::resource(model = Category, policy = CategoryPolicy, user = User, slug = "unlabeled-categories")]
impl UnlabeledCategoryResource {
    fn form(form: Form<Category>) -> Form<Category> {
        form.components((
            TextInput::new(Category::name).required().label(""),
            TextInput::new(Category::slug).required(),
        ))
    }

    fn table(table: Table<Category>) -> Table<Category> {
        table.columns((
            TextColumn::new(Category::name),
            TextColumn::new(Category::slug).label(" "),
        ))
    }
}

#[test]
#[should_panic(
    expected = "UnlabeledCategoryResource has an empty label on the form's `name` (TextInput), the column `slug`"
)]
fn an_empty_label_fails_at_boot_naming_the_resource_and_the_field() {
    let _ = Panel::<User>::new(any_user).resource(UnlabeledCategoryResource::new());
}

#[halogen::resource(model = Category, policy = CategoryPolicy, user = User, slug = "uploads")]
impl UploadsResource {
    fn form(form: Form<Category>) -> Form<Category> {
        form.components((
            TextInput::new(Category::name).required(),
            TextInput::new(Category::slug).required(),
        ))
    }

    fn table(table: Table<Category>) -> Table<Category> {
        table.columns((TextColumn::new(Category::name),))
    }
}

#[test]
#[should_panic(expected = "UploadsResource's slug `uploads` is taken")]
fn a_slug_that_the_panel_uses_fails_at_boot() {
    let _ = Panel::<User>::new(any_user).resource(UploadsResource::new());
}

#[halogen::resource(model = Category, policy = CategoryPolicy, user = User, slug = "topics")]
impl TopicResource {
    fn form(form: Form<Category>) -> Form<Category> {
        form.components((
            TextInput::new(Category::name).required(),
            TextInput::new(Category::slug).required(),
        ))
    }

    fn table(table: Table<Category>) -> Table<Category> {
        table.columns((TextColumn::new(Category::name),))
    }
}

#[test]
#[should_panic(expected = "TopicResource's slug `topics` is taken")]
fn a_slug_that_another_resource_has_fails_at_boot() {
    let _ = Panel::<User>::new(any_user)
        .resource(TopicResource::new())
        .resource(TopicResource::new());
}

#[halogen::resource(model = Category, policy = CategoryPolicy, user = User, slug = "category-trees")]
impl CategoryTreeResource {
    fn form(form: Form<Category>) -> Form<Category> {
        form.components((
            TextInput::new(Category::name).required(),
            TextInput::new(Category::slug).required(),
        ))
    }

    fn table(table: Table<Category>) -> Table<Category> {
        table
            .columns((
                TextColumn::new(Category::name),
                TextColumn::new(Category::parent_id).sortable(),
            ))
            .cursor_paginate()
    }
}

#[test]
#[should_panic(expected = "CategoryTreeResource can't sort by `parent_id`")]
fn a_cursor_table_refuses_to_sort_by_a_nullable_column() {
    CategoryTreeResource::new();
}

/// Assigns a category to a staff member, whose select the category form doesn't have.
#[derive(Action)]
pub struct AssignCategory;

#[derive(Input, Serialize, Deserialize)]
pub struct AssignCategoryInput {
    pub user_id: i64,
}

#[halogen::resource(model = Category, policy = CategoryPolicy, user = User, slug = "assigned-categories")]
impl AssignedCategoryResource {
    fn form(form: Form<Category>) -> Form<Category> {
        form.components((
            TextInput::new(Category::name).required(),
            TextInput::new(Category::slug).required(),
        ))
    }

    fn table(table: Table<Category>) -> Table<Category> {
        table.columns((TextColumn::new(Category::name),))
    }

    fn record_actions(actions: Actions<Self>) -> Actions<Self> {
        actions.add::<AssignCategory>()
    }
}

impl Action<AssignedCategoryResource> for AssignCategory {
    type Input = AssignCategoryInput;

    fn definition(
        definition: ActionDefinition<Category, AssignCategoryInput>,
    ) -> ActionDefinition<Category, AssignCategoryInput> {
        definition.schema((Select::relationship(AssignCategoryInput::user_id, User::name).label("Staff member"),))
    }

    async fn authorize(_user: &User, _category: &Category) -> laravel::Result<Access> {
        Ok(Access::allow())
    }

    async fn handle(
        _category: &mut Category,
        _user: &User,
        _input: AssignCategoryInput,
    ) -> laravel::Result<ActionResult> {
        Ok(ActionResult::default())
    }
}

#[test]
#[should_panic(
    expected = "AssignedCategoryResource's form has no relationship select of the same column and title as the action \
                `assign-category`'s `user_id`"
)]
fn a_modal_relationship_select_without_the_forms_fails_at_boot() {
    let _ = Panel::<User>::new(any_user).resource(AssignedCategoryResource::new());
}
