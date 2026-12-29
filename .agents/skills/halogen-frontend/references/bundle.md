# The bundle and rendering on the server

This names React's files. Vue and Svelte have them at the same path, as [the renderers](../SKILL.md#the-renderers) says.

## Rendering on the server

`src/ssr.ts` renders the panel's pages for `Panel::ssr`. `vite.ssr.config.ts` builds it into `dist/ssr/ssr.js`, one file with every package in it, which Node runs alone. Only a host that renders on the server embeds it: each renderer's crate has it behind the `ssr` feature, and Go in the renderer's package `ssr`, such as `react/ssr`. `app.tsx` and `ssr.ts` share `lib/panel-app.tsx`, so the browser takes over the tree that the server drew.

- **No DOM in a render.** A component reads `window`, `document` and storage in an effect or a handler only, and a module reads none of them as it loads. `pageAddress()` and `resolveUrl(url)` of core stand for `window.location`, and `lib/body.ts` is the container of a popup.
- **What only the browser knows** comes after hydration: `useBrowserState(rendered, read)` for a kept state, `useIsHydrated()` for anything else, both in `hooks/use-hydrated.ts`, and a server snapshot for `useSyncExternalStore`. The server draws at the width of a desk.
- **What only the browser draws**, as an editor, a chart or a host's component, goes in `BrowserSuspense` with a fallback of its size. Add its module to `browserOnly` of `vite.ssr.config.ts`, which keeps its packages out of the file.
- **A lazy part** needs nothing more than `lazyExport`, whose export names stay unique. The server loads them all as it starts, and its answer names those that it drew. `loadPage` waits for their code before React hydrates: a part without its code loses what the user does there.
- **The page's content is inert** until it has hydrated. The navigation isn't, since its links work as links.
- **A text that follows the clock**, such as "3 minutes ago", has `suppressHydrationWarning` on its element.
- **One process serves every user.** Nothing of a page stays in a module but what is the same for all: the catalogs by URL and the icons' drawings by name.
- **The log** names a failed page's component and the place in the code, never the error's message, which can quote a prop.

`ssr.test.tsx` builds the file, renders each case of the corpus and each kind of page with it in a Node process of its own, and hydrates the markup in jsdom without a difference. A new kind of page joins `PAGES` in `ssr.ts` and the test's list.

## The bundle

Each renderer's `vite.config.ts` builds `dist/panel`, served under `/vendor/halogen-<renderer>/`: `app.js`, `app.css`, `fonts.css`, the modules under `runtime/` that the import map shares, `version.json`, `manifest.json` and hashed assets. A second config builds [`ssr.js`](#rendering-on-the-server) into `dist/ssr`, and a third [`screen.html`](assistant.md#a-screen-in-an-ai-client) into `dist/mcp`. `writing-halogen-rust-packages` describes what the crate does with each.

- **The shared modules** are core, its registry, Inertia's core and its adapter for the framework, the renderer's host API, TipTap's core and the framework itself, with what its compiler imports: `react/jsx-runtime`, or Svelte's `svelte/internal/*`. A module that a host must share joins the config and each backend's list.
- **Groups.** `codeSplitting.groups` cuts what pages share by what a page is, with no plugin of ours: the framework's (`react`, in React's), `app`, `base`, the named `icons`, `form`, `panel`, `overlays`, `records`, `lists`, `record-form`, `record` and `table`. A group takes the modules that its `test` names with all that they import, except what a group above it took, so chunks import upwards alone. Login stops at `form`, with no `icons`: `base` names the icons that the form draws, which the panel's pages draw too, and `icons` takes the rest that two chunks share. The dashboard takes `panel` beyond `base`, a list `panel`, `records`, `lists` and `table`, and Create, Edit and View `form`, `panel` and `records`, with `record-form` for Create and Edit and `record` for View. `panel` holds core's `formatted-date` and `progress`, which a stat and a column both use, so that a widget waits for no list's chunk. A record page's relation managers load with the page that has them, from a chunk of their own, since their tabs import the form's group. `overlays` holds what every modal, confirmation and dialog draws, which load together on a page's first one.
- **`base` holds the registry's input group and its textarea,** which the assistant's and a discussion's composers draw, so that neither composer loads the form's group.
- **Prefetch links carry `crossorigin`,** since a module's import is a CORS request, which reuses a prefetched file only of the same mode. Without it, each chunk that a page prefetches and then imports is fetched twice.
- **A page's module is in no group,** since the manifest must keep its key for the backends to preload it.
- **A module that moves between families** can make a page load a group that it has no other use for, as a static import of a module of `form` brings the whole `form` chunk. Name it in the `test` of the highest group whose pages all use it. The build's manifest shows the miss: it says which chunk imports which.
- **Lazy parts** stay out of the groups: a control, an editor, a widget of the renderer, a table inside a page, a dialog, a confirmation, a menu, a filter, a discussion, the reorder's drag and drop, the assistant. A split must save more than its request costs, so a part that every page of a family draws belongs to the family.
- **Fonts** stay files, since the policy refuses `data:` URLs.

### When code loads

| Code | Starts |
|---|---|
| The entry, the page and its layout | With the document: each backend writes a `modulepreload` for each chunk of their static closure |
| The panel's other pages | When the browser is idle, by the document's `prefetch` links |
| The controls, charts and tables that the props name, a screen's chart and table, a record's discussion button, and the links to its neighbours where a list led to it | With the page's own code: `resolve` calls `startChunks` of `lib/page-chunks.ts`, which waits for none. Core's `pageStarter` picks them from the renderer's `chunks`, there and in `form/form-chunks.ts` |
| An action's dialog | With the intent: `startsAction` of `actions/action-chunks.ts` starts it on pointer down and focus. Its data starts with the click |
| The assistant | With the intent: its button's pointer down or focus, its shortcut, or the palette's item |
| The reorder's drag and drop | As the pointer or the focus reaches **Reorder**, or with the click |
| A field's suggestion, a form's table of contents, the side panel's handle | With the first one that shows |
| The page's messages | With the document's own links: each backend preloads the module first, and `resolve` waits for it |

A part that loads on use joins the map of its kind, so that one import serves both `lazyExport` and the early start.

### Compression

`vite-plugin-compression2` writes a Brotli copy beside each script and stylesheet of 1 KiB or more, `app.js.br`. Each backend sends it to a browser that accepts Brotli, and any other file compressed on the request. There are no gzip copies: they would grow the crate, which crates.io caps at 10 MB, for clients that gain little.

### Sizes

CI gates no size: a page's JavaScript and The Forge's trace are measurements, never limits.

| What | Where it shows | Who measures it |
|---|---|---|
| JavaScript loaded before the first paint | See `docs/production/performance.md#where-the-time-goes` for caching and transfer checks | Trace the initial chunks in the build's Vite manifest |
| The round trips, requests and bytes of a page of The Forge, cold and repeated | The trace's summary in a run of `nightly.yml` | The trace (`testing-halogen`) |
| What a letter, a selection, a poll and a badge response render | `resource-form.test.tsx`, `data-table-renders.test.tsx` and `app-layout-renders.test.tsx` | `npm test` |

- A page's size counts the static closure of the entry, the page and its layout in the bundle's Vite manifest, each shared file once.
- To find what grew, read a build's manifest: compare each page's closure, chunk by chunk, with `main`'s committed one, and follow the `imports` of a chunk that a page shouldn't load. A build with `build.sourcemap` on a branch that never merges tells a chunk's bytes by module.
- A change that makes a page load much more says so in its pull request, with the measurement and the reason.
