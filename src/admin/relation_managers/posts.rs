use halogen::Icon;
use halogen::form::{Form, Select, TextInput};
use halogen::table::{IconColumn, Table, TextColumn};

use crate::admin::resources::{STATUSES, subcategories};
use crate::models::{Category, Post, Tag, User};

/// A user's posts, under the user's edit page, whose modal tags and files them. A post created here
/// is the user's.
#[halogen::relation_manager(relationship = User::posts, record_title_attribute = "title", icon = Icon::Newspaper)]
impl PostsRelationManager {
    fn form(form: Form<Post>) -> Form<Post> {
        form.components((
            TextInput::new(Post::title).required().max_length(255),
            Select::new(Post::status).options(STATUSES).default("draft"),
            Select::belongs_to_many(Post::tags, Tag::name),
            Select::relationship(Post::category_id, Category::name).label("Category"),
            Select::new(Post::subcategory_id)
                .label("Subcategory")
                .options_from(Post::category_id, subcategories),
        ))
    }

    fn table(table: Table<Post>) -> Table<Post> {
        table.columns((
            TextColumn::new(Post::title).sortable().searchable(),
            TextColumn::new(Post::status).badge().labels(STATUSES),
            IconColumn::new(Post::published).boolean(),
        ))
    }
}
