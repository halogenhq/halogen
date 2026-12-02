use app::models::{Post, User};
use halogen_relations::{Table, TextColumn};

fn main() {
    let _ = Table::<Post>::new().columns([TextColumn::count(User::posts)]);
}
