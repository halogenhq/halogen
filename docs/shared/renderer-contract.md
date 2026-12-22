---
title: Renderer Contract
description: Check the files, runtime imports, Inertia behavior and accessibility guarantees a panel expects from its renderer.
type: reference
related:
  - shared/write-a-renderer
  - shared/pages
  - shared/element-contract
  - shared/design-tokens
---

The panel embeds the renderer's built bundle and serves it at `/vendor/halogen-{id}/`. Use that base for every chunk and font.

## Bundle files

| File | Requirement |
|---|---|
| `app.js` | Start Inertia and resolve the page. |
| `app.css`, `fonts.css` | Ship the default stylesheet and fonts separately so a theme can replace the stylesheet. |
| `manifest.json` | Include the entry, runtime modules, page modules and their imported chunks in Vite's manifest. |
| `version.json` | Write `{"schema":1}` using core's `VERSION`. A missing, malformed or mismatched version prevents boot. |
| `ssr.js` | Include for server rendering. |

Give the server the renderer ID, package, stylesheet import, runtime entries, page source directory, component extension and generator templates. For example, `Halogen/Resources/Index` resolves to `src/pages/Resources/Index.tsx` for a renderer using `src/pages` and `tsx`.

### Compressed copies

Place optional Brotli files beside their originals as `app.js.br` and similar. Leave them out of the manifest. Request the original URL. A client accepting `br` with positive weight can receive the copy with the original media type. Otherwise the server can compress the original on demand. Encodings share a weak `ETag` and responses vary by `Accept-Encoding`.

## Root document

Mount at `#app` with the supplied Inertia page. Preserve the document's language, direction, brand variables and request nonce. Use `cspNonce` for dynamically inserted styles and scripts.

Preload `panel.catalogUrl` first, then the entry's static imports, the visited page's code and its dependencies. The error page preloads only the entry's static imports alongside the catalog. After the entry script, prefetch remaining panel pages with `as="script"` and `crossorigin`. Skip account, OAuth, error and screen pages. Leave dynamic imports until requested. Resolve [page components](pages.md#page-components) lazily and start loading their controls while the page module downloads.

Preserve cascade order.

1. Load `fonts.css`.
2. Load `app.css` or its replacement theme.
3. Layer theme presets in registration order.
4. Add stylesheets for the [asset modules](element-contract.md#asset-module-contract) the page uses.
5. Keep the `halogen-module-stylesheets` meta element as the insertion point for later modules.
6. Load the panel's own stylesheets last.

## The import map

When the panel uses asset modules, put the import map before module scripts. Resolve each shared specifier to one runtime instance.

| Specifier | Bundle file |
|---|---|
| `@halogenhq/core` | `runtime/halogen-core.js` |
| `@halogenhq/core/registry` | `runtime/halogen-core-registry.js` |
| `@inertiajs/core` | `runtime/inertia-core.js` |
| `@tiptap/core` | `runtime/tiptap-core.js` |

The React renderer also maps `react`, `react/jsx-runtime`, `react-dom`, `@inertiajs/react` and `@halogenhq/react`. Import its exported controls directly. The map has no `@ui-sdk/*` entries.

## Render on the server

Ship one self-contained Node ES module. Read adjacent `halogen.json` for `messages` keyed by catalog URL and `versions` for the panels. Export `serve({ host, port })` to start Inertia's server, defaulting to `127.0.0.1:13714`. Export `render(page)` to return `{ head, body }` or `null` for browser rendering.

Isolate each request's data. Keep props out of logs. Leave placeholders for editors and host components. Match the first browser render to the HTML. Keep content inert until hydration, then apply browser storage, viewport and clock preferences.

## Requests

Use core's `visitOptions` as Inertia's default. It sends `X-Halogen-Save-Session: true` for writes and synchronous partial visits using `only`, `except` or `reset`. Preserve it through redirects to collect [flash data](routes.md#flash-and-errors). Whole visits save automatically. Background reloads let an idle session expire.

Wait for active visits before writing. Make prop reloads wait for writes and cancel stale reloads when a write starts. JSON reads, uploads and channel authorization can start immediately. Handle `401` through `followSession` so a user can sign back in without losing a draft. With unsaved changes, leave the page open and offer sign-in in another tab. Otherwise navigate to login. Let the global handler receive `401` even if the visit handles other exceptions.

## Drawing requirements

- Draw every supported built-in and every corpus state. Size responsive layouts by their container, including inside modals.
- Preserve once, partial, deferred and live props. Show a busy skeleton when `watchSlowVisits` signals a pending page change after 300 ms.
- Resolve scoped hooks and computed props. Apply `pages` to the Inertia component name and `resources` to its resource slug. Request `renderHookProps` by `propsKey` for visible hooks. Show translated [failure notices](element-contract.md#failure-behavior) in place.
- Render [catalog text and supplied icons](catalog.md) on first paint. Follow locale changes across visits. Preserve the authorized projection of each record.
- Expose the documented [tokens and hooks](design-tokens.md).

## Accessibility [#accessibility]

Target WCAG 2.2 AA. Give each control an accessible name and associate its instructions and errors. Pass `id`, `ariaDescribedBy`, `error` and `disabled` to the control inside a custom field. Elements use `controlId` and `describedBy`. Name icon buttons by action. Require meaningful image alternatives or mark decoration. Pair status colors with text.

Provide **Skip to content**. Move focus to page content after navigation and to the first invalid control after validation. Keep focus visible beneath sticky bars. Contain focus in dialogs and restore it to the trigger on close.

Support keyboard use of menus, tabs, selects and reordering. Provide a pointer alternative to dragging. Announce loading, result counts, selection, validation and changed positions. Preserve the caret during edits.

Check contrast, zoom, narrow containers, reduced motion and both color schemes with real content. Test the [panel shortcuts](../panels/command-palette.md#keyboard-shortcuts) and read announcements with a screen reader.
