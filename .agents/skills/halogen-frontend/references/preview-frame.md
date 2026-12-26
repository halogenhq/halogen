# The docs' preview frame

halogenhq.dev shows each previewed sample in an `<iframe>` that draws the sample's frozen scene with the real renderer. `packages/react/preview/` is that frame. It is no part of the panel's bundle or the published package. `testing-halogen` says how a scene is frozen and checked.

| File | What it does |
|---|---|
| `scene.tsx` | `scenePage` gives a scene its page props, and `SceneView` draws it. The corpus, the previews' test and the frame share it |
| `main.tsx` | The frame: it loads one scene, starts Inertia on it and talks to the parent |
| `client.ts` | `previewClient`, which answers a select's options, an action's modal and a peek from the scene, and refuses anything else |
| `drawings.ts` | `drawingsIn`, the drawings that a server would send for the icons that a scene names |
| `rest.ts` | `atRest`, when a scene has stopped changing |
| `index.html` | The document, with a padding around the scene, no minimum height, and no room for the top bar that a scene doesn't have |

A scene's kinds are types of `conformance/corpus/case.schema.json`. `sceneKind` and `isScene` of `@halogenhq/conformance/scene` tell them apart. A kind that you add joins the schema, `SceneView` and each implementation's mappings.

## Build it

```sh
npm run build:preview --workspace @halogenhq/react -- --outDir <folder>
```

The paths are relative, so any folder serves it. `?scene=<section>/<page>/<name>` picks a file of `conformance/previews`, each in a chunk of its own, and an unknown name fails. `?appearance=dark` starts in dark.

The website is a separate repository, deployed by hand. It builds the frame from its copy of this one, and checks the embedding there.

## Messages

| Message | Direction | Meaning |
|---|---|---|
| `{ halogenPreview: { appearance: 'light' \| 'dark' } }` | To the frame, from its parent alone | Switch the theme |
| `{ halogenPreview: { height } }` | To the parent, on each change | The document's height, rounded up |
| `{ halogenPreview: { ready: true } }` | To the parent, once | The scene is at rest |

The site shows a picture of the scene and swaps in the frame when it is ready, at the height that it reserved. Two things break that: a height that changes after `ready`, and a part that still loads at `ready`.

## At rest

`atRest` looks at a drawn frame, waits for what it finds and looks again, until it finds nothing: an animation or a transition that ends, a font that loads, and a mounted `Loading` (`@/components/suspense`). An endless animation doesn't count.

- A lazy part under Halogen's `Suspense` counts by itself. An import outside a boundary mounts `Loading` beside it, as the scene's toasts do until `toast()` has added them.
- React's own `Suspense` would let the frame report too early.

## Open a list or a dialog

A form scene's `open` names the field whose list opens, as the keyboard opens it. `press`, in a scene's `props`, names the buttons to press in order. `Opened` in `scene.tsx` does both and counts as loading until the popup has drawn. It reserves the room that a popup needs under its control, and again for one that opens inside another. Each time it waits up to 400 ms for the parent to give the frame that height. Then it fits the popups.

Such a frame takes the focus, and a popup closes when another frame takes it. A page with several loads each when its reader asks for it.

## What a scene can't do

- The frame cancels every visit. What a list shows sorted, grouped or filtered is in its props.
- A toast is fixed, so the scene reserves the height that it needs.
- It answers what the scene holds alone: a select's search from `options`, a peek from `peeks` by its URL, and an action's modal. A table in a dialog and a host's own component have no server or module behind them.
- An uploaded file shows its picture when `props.fileUrls` has a `data:` URL for it, and a filter's labels come from `props.filterIndicators`. Every action is allowed.
- Check a frame at the widths of the docs' column, in both themes, at the height that it posts. A taller viewport moves what is fixed.
