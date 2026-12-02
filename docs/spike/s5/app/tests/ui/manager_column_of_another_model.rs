use app::models::User;
use halogen_relations::{RelationManager, Relations, TextColumn};

fn main() {
    let _ = Relations::<User>::new().manager(RelationManager::new(User::posts).columns([TextColumn::new(User::name)]));
}
