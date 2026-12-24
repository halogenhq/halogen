//! The Svelte renderer keeps the renderer contract with the bundle that `packages/svelte` builds.

use halogen_svelte::Svelte;

#[test]
fn the_svelte_renderer_conforms() {
    halogen::testing::assert_renderer_conforms::<Svelte>();
}
