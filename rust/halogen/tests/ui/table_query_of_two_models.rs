mod support;

use halogen::table::SortDirection;
use halogen::testing::TestPanel;

support::model!(Post { id: i64, title: String });
support::model!(User { id: i64, name: String });

fn list(panel: TestPanel<'_, User>) {
    let _ = panel.sort(Post::title, SortDirection::Desc).filter(User::name, "Ann");
}

fn main() {}
