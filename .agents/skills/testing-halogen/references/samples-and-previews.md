# The docs' samples and previews

`writing-halogen-docs` owns the pages, the region IDs and the include syntax. This page covers the tests that hold them.

## Samples

| What | Where | Check |
|---|---|---|
| Rust variants | The library of a docs crate, `rust/examples/shop/docs/<group>/src/` | `cargo test -p halogen-shop-docs-<group>` |
| Rust test samples | The crate's `tests/samples/`, on the seeded shop | The same |
| The reader's app | Shop's own `src/` and `tests/` | `cargo test -p halogen-shop` |
| Rejected Rust samples | Shop's `tests/compile_fail/` | `cargo test -p halogen-shop --test compile_fail` |
| Go samples | `go/examples/shop/docs/<section>/<page>/`, and `tests/samples` for those that no page includes | `go vet ./...` and `go test ./docs/...` in Go Shop |
| Frontend samples | `packages/<renderer>/samples/<page>/`, a file in every renderer for each include | `npm run types:check --workspace @halogenhq/react` and `npm run test:docs` |
| Samples that need a database in both implementations | `conformance/http/samples/`, an HTTP case each, on Shop's seed | `cargo test -p halogen-shop --test samples`, and `go test ./tests/samplecases` in Go Shop |
| The pages' structure | Front matter, navigation, each language's rendering, includes, links, anchors and Go's pages | `npm run test:docs` at the repository's root, with no database |
| A plugin crate and a theme | Shop's `tests/plugin_crate.rs` and `docs/extending` | `cargo test -p halogen-shop --test plugin_crate` |

A target of the previews crate expands about 20 resources at most, as its `Cargo.toml` says, so a section with more splits into targets of their own.

## Frozen previews

A previewed sample has a frozen scene, `conformance/previews/<section>/<page>/<name>.json`, named by the region's ID. Every implementation compares its builders with it, the renderer draws it, and the site embeds it. A command writes what the builders give, and you write the rest.

- **Rust:** `rust/examples/shop/docs/previews` has a target for each section, `tests/<section>.rs`. The larger sections split into more: the infolists' text entry, the tables' text column and text formatting, the resources' related pages, and what guards an account (`users_access.rs`). Its `scenes()` maps each region to the builder that the region shows. Each scene is a test named by its region, and one more test checks that the mapped, the previewed and the frozen regions are the same set.
- **Go:** `go/examples/shop/tests/scenes` maps the same regions, the common kinds in `scenes_test.go` and what one section needs in `<section>_test.go`. `TestEachRegionWithAPreviewHasAScene` catches a region without a mapping.

| Kind | Rust | What is compared |
|---|---|---|
| A form or a layout | `form_scene(form)` | `form` |
| A list | `list_scene::<R>()` | The resource's `table` |
| An infolist | `infolist_scene::<R>()` | `infolist` |
| A record's action | `action_scene(actions)`, or `row_scene(actions)` in a list's row | `actions`, or `recordActions` |
| A bulk action | `bulk_scene(actions)` | `toolbarActions` |
| A widget | `widget_scene(content)` | `data.preview` |
| A notification | `notification_scene(notification)` | `toasts` |
| A resource's page | `resource_page_scene::<R>()`, or `resource_page_scene_beside::<R, C>()` with a related resource | `resource` and `headerActions`, as Shop's application answers an admin |

`preview!`, in `tests/preview/mod.rs`, wraps a free table or infolist builder in a resource, which a relationship column or entry needs to find its relation.

### Change a scene

1. Run the sample's target, as `cargo test -p halogen-shop-docs-previews --test forms`. A difference names its JSON pointer.
2. Decide which side is right, from the contract and the sample's intent.
3. If the sample is right, write its part with `HALOGEN_WRITE_SCENES=1 cargo test -p halogen-shop-docs-previews --test forms`. A filter such as `forms/select/` after `--` picks the scenes. The command leaves the records, options and states as they are, and `CI` turns it off.
4. Read the diff of `conformance/previews` as you read code: each change must follow from yours. Go and PHP compare with the same file, so a fault that all three share shows nowhere else.
5. Edit the records, options and states that the page needs by hand.

For a new scene, write the file with its records and states, and `{}` as the builders' part. A sample without a scene fails, with the variable too.

`conformance/corpus` has no such command. Its files come from the contract, never from a builder's output.

A scene is at rest, once it has opened the list or pressed the buttons that `open` and `press` name. It can't show a closure over the record, a save in progress, a hover, a timeout or a host's own component, and a list's groups, counts and sorts must be in its props. Leave the `preview` off a sample that needs one of those.

## The renderer and the frame

`npm test --workspace @halogenhq/react -- previews` runs `packages/react/src/previews.test.tsx`, which draws every scene with `scenePage` and `SceneView` from `packages/react/preview/scene.tsx`. It fails on an empty page, an unknown component or a console error, and on an action scene whose modal lacks a footer action that the action declares.

The frame itself, its messages and what its `ready` waits for are in `halogen-frontend`'s [preview-frame.md](../../halogen-frontend/references/preview-frame.md). To look at a scene, build the frame with `npm run build:preview --workspace @halogenhq/react`, serve it on a free port and open `?scene=<section>/<page>/<name>`, with `&appearance=dark` for the dark theme. Compare the labels, values, icons, colours and disabled states on screen with the sample's alt text, in both themes and at the docs column's widths.
