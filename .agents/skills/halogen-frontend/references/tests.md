# The packages' tests

`testing-halogen` says where a test goes.

`testing-halogen` says where a test goes. For the packages:

- **Environment.** Vitest runs in Node, and a suite that needs a document starts with `// @vitest-environment jsdom`.
- **The setup** (each renderer's `vitest.setup.ts`) gives an English page, the stubs that UI SDK's testing guide asks for, and fails on UI SDK's development warnings. A media query follows `window.innerWidth`, so mock its getter to test a phone. A component without a `PanelProvider` above it reads the mocked page.
- **A count of renders** takes `PageContext` and `reload` of `src/test/page.ts` for the responses and `counted` of `src/test/commits.tsx` around each part, and unmocks `@/lib/panel-context`.
- **A request** in a test answers through a spy on `http.getClient`, or on `fetch` for a stream. Make the spy in the test's own `beforeEach`, so that `restoreAllMocks` never leaves the next test without it.
- **A shipped component** is tested for what Halogen adds: its name, value, callback and submission, the focus after it closes, and the keys that a composition changes. UI SDK tests its own parts.
- **A core primitive** is tested with `@ui-sdk/core/testing`: pointer, keys, tab stops, state attributes, server rendering and direction. A part whose focus is a tab stop carries its `tabindex`.
- **A shared pattern** has its case in `patterns/patterns.test.tsx`, and a field its own test file. The assistant's states each pass axe in `assistant.test.tsx`, and a screen's in `screens.test.tsx`.
- **The assistant's stream** has its cases in `conformance/assistant/streams/`, which core's reader runs whole and cut at every chunk.
- Layout, contrast, the top layer and the type-ahead need a browser.
- Each suite passes alone and in any order.
