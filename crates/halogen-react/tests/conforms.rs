//! The React renderer keeps the renderer contract with the bundle that `packages/react` builds.

use halogen_react::React;

#[test]
fn the_react_renderer_conforms() {
    halogen::testing::assert_renderer_conforms::<React>();
}
