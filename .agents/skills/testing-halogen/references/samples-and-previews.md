# The docs' samples and previews

`writing-halogen-docs` owns the pages, the region IDs and the include syntax. This page is about the tests that hold them.

## Samples

| What | Where | Check |
|---|---|---|
| Rust variants | The library of a docs crate, `rust/examples/shop/docs/<group>/src/` | `cargo test -p halogen-shop-docs-<group>` |
| Rust test samples | The crate's `tests/samples/`, on the seeded shop | The same |
| The reader's app | Shop's own `src/` and `tests/` | `cargo test -p halogen-shop` |
| Rejected Rust samples | Shop's `tests/compile_fail/` | `cargo test -p halogen-shop --test compile_fail` |
| Go samples | `go/examples/shop/docs/<section>/<page>/`, and `tests/samples` for those that no page includes | `go vet ./...` and `go test ./docs/...` in Go Shop |
| Samples that need a database in both editions | `conformance/http/samples/`, an HTTP case each, on Shop's seed | `cargo test -p halogen-shop --test samples`, `go test ./tests/samplecases` in Go Shop |
| The pages' structure | Front matter, navigation, the outline, includes, anchors, Go's coverage | `cargo test -p halogen-shop --test docs_pages`, with no database |
| A plugin crate and a theme | Shop's `tests/plugin_crate.rs` and `docs/extending` | `cargo test -p halogen-shop --test plugin_crate` |

A target of the previews crate expands at most about 20 resources, as its `Cargo.toml` explains. A page with more gets a target of its own.

## Frozen previews

A previewed sample has a frozen scene, `conformance/previews/<section>/<page>/<name>.json`, named by the region's ID. Both editions compare their builders with it, the renderer draws it, and the site embeds it. Neither edition writes it.

- **Rust:** `rust/examples/shop/docs/previews` has a target per section, `tests/<section>.rs`, and one more for a page with many resources. Its `scenes()` maps each region to the builder that the region shows. Each scene is a test named by its region, and one more test says that the mapped, the previewed and the frozen regions are the same set.
- **Go:** `go/examples/shop/tests/scenes/scenes_test.go` maps the same regions in `scenes`, `pageScenes`, `inputScenes`, `widgetScenes` and `toastScenes`. `TestEachRegionWithAPreviewHasAScene` catches one without a mapping.

| Kind | Rust | What is compared |
|---|---|---|
| A form or a layout | `form_scene(form)` | `form` |
| A list | `list_scene::<R>()` | The resource's `table` |
| An infolist | `infolist_scene::<R>()` | `infolist` |
| A record's action | `action_scene(actions)` | `actions` |
| A widget | `widget_scene(content)` | `data.preview` |
| A notification | `notification_scene(notification)` | `toasts` |
| A resource's page | `resource_page_scene::<R>()`, or `resource_page_scene_beside::<R, C>()` with a related resource | `resource` and `headerActions`, as Shop's application answers an admin |

`preview!`, in `tests/preview/mod.rs`, wraps a free table or infolist builder in a resource, which a relationship column needs to find its relation.

### Change a scene

1. Run the sample's test: `cargo test -p halogen-shop-docs-previews --test forms`. It names the JSON pointer that differs and writes the sample's parts under the target directory's `tmp/previews/`.
2. Decide which side is right, from the contract and the sample's intent.
3. Edit the frozen scene by hand: the builders' part, and the records, options and states that the page needs to draw it.
4. Run Rust's, Go's and the renderer's check.

A scene is at rest. It can't show a closure over the record, a saving, a hover or a timeout, and a list's groups, counts and sorts must be in its props. Leave the `preview` off a sample that needs one of those.

## The renderer and the frame

`npm test --workspace @halogenhq/react -- previews` runs `packages/react/src/previews.test.tsx`, which draws every scene with `scenePage` and `SceneView` from `packages/react/preview/scene.tsx`. It fails on an unknown component, a console error or an empty page.

The frame itself, its messages and the rest that its `ready` waits for are in `halogen-frontend`'s [preview-frame.md](../../halogen-frontend/references/preview-frame.md). To look at a scene, build the frame with `npm run build:preview --workspace @halogenhq/react`, serve it on a free port and open `?scene=<section>/<page>/<name>`, with `&appearance=dark` for the dark theme. Compare the labels, values, icons, colours and disabled states on screen with the sample's alt text, in both themes and at the docs column's widths.
