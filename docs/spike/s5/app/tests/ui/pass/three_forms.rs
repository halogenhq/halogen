use app::models::{Post, User};
use halogen_relations::{RelationManager, Relations, SelectFilter, Table, TextColumn};

fn table(table: Table<Post>) -> Table<Post> {
    table
        .columns([TextColumn::new(Post::title), TextColumn::count(Post::comments)])
        .filters([SelectFilter::relationship(Post::user, User::name)])
}

fn relations(relations: Relations<User>) -> Relations<User> {
    relations.manager(
        RelationManager::new(User::posts).columns([TextColumn::new(Post::title), TextColumn::count(Post::comments)]),
    )
}

fn main() {
    let _ = (table(Table::new()), relations(Relations::new()));
}
