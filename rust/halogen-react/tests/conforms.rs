//! The React renderer keeps the renderer contract with the bundle that `packages/react` builds, and its
//! stubs are the copies of `packages/react/stubs`, which the generators of both implementations write from.

use halogen::Renderer;
use halogen_react::React;

#[test]
fn the_react_renderer_conforms() {
    halogen::testing::assert_renderer_conforms::<React>();
}

#[test]
fn the_stubs_are_the_packages() {
    let source = concat!(env!("CARGO_MANIFEST_DIR"), "/../../packages/react/stubs");
    let mut files: Vec<String> = std::fs::read_dir(source)
        .expect("packages/react/stubs")
        .map(|entry| entry.expect("a stub").file_name().to_string_lossy().into_owned())
        .collect();
    files.sort_unstable();
    let mut copies: Vec<String> = React::STUBS
        .iter()
        .map(|(name, _)| {
            if name.starts_with("component.") || name.starts_with("page.") {
                format!("{name}.tsx.stub")
            } else {
                format!("{name}.stub")
            }
        })
        .collect();
    copies.sort_unstable();
    assert_eq!(copies, files, "each stub of packages/react/stubs, and no other");
    for (name, stub) in React::STUBS {
        let file = files
            .iter()
            .find(|file| file.starts_with(&format!("{name}.")))
            .expect("the stub's file");
        let source = std::fs::read_to_string(format!("{source}/{file}")).expect("the stub");
        assert_eq!(
            *stub, source,
            "the `{name}` stub differs from packages/react/stubs/{file}"
        );
    }
}
