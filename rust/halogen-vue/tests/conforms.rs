//! The Vue renderer keeps the renderer contract with the bundle that `packages/vue` builds.

use halogen_vue::Vue;

#[test]
fn the_vue_renderer_conforms() {
    halogen::testing::assert_renderer_conforms::<Vue>();
}
