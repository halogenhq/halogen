//! The Tags plugin, the crate `halogen-tags`: a meetup's topics are Spatie's tags of the type `topic`, one set that both
//! titles share, which the editors name and keep on the Topics page and among which the community team chooses. The
//! crate's own tests cover the field, the filter and the page in depth.

use app::admin::topics::plugin;
use app::models::User;
use halogen::testing::assert_plugin_conforms;
use halogen_react::React;

#[test]
fn the_tags_plugin_conforms() {
    assert_plugin_conforms::<User, React>(plugin());
}
