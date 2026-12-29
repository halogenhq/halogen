# UI SDK

Halogen is built on UI SDK the way that UI SDK documents it. Read the `ui-sdk` skill first. It comes from the installed package, so it matches the version that the code runs on. This page adds what Halogen decides on top.

## Find the part

1. Open `node_modules/@ui-sdk/react/docs/llms.txt`, or `vue`'s or `svelte`'s, which ship the same parts under the same subpaths, then the component's page: its composition, its API, its state attributes and the reasons of its change callback.
2. No page? Look the behaviour up in the skill's `references/build-interface.md`. A listbox, menu, dialog, tab list, slider, toolbar, tree, live region or measured popup written by hand needs a reason that the review can check. Halogen accepts two: the panel's own pagination, since UI SDK's numbers pages from a `pageCount` that simple and cursor paginators lack, and the searchable tenant menu as a popover of links and buttons, since a menu's pointer focus takes the text field's input.
3. Still missing? Name its WAI-ARIA pattern and build a primitive in core, by `references/create-component.md`: `definePrimitive` over the public blocks, such as `createRovingFocus`, `createReorder` or `createFocusRecovery`. `sortable.ts`, `rows.ts` and `board.ts` are examples. The renderer draws one with `createParts`.
4. When the docs and the declarations leave a question open, answer it with a small test, never from `dist/*.js`.

Number fields are the documented exception to UI SDK's Number Input, which reverts what it can't read and holds a number. Halogen keeps the text and the digits for the server.

## Registry primitives

In React, `components/ui/` is what `npx shadcn@<pinned>` writes for the base in `components.json`, with Halogen's classes in place of the few that don't suit every use. In Vue and Svelte it is the same primitives over their UI SDK package, a folder for each, with React's classes and slots. The formatter and the linter skip React's, which keeps the CLI's own layout.

- Edit a primitive's class when every use of it needs the change, in the three renderers at once. Its structure and its props stay the registry's.
- For one use, compose around a primitive in the component that uses it, or in `components/patterns/` when two do, with its CSS in core's `css/patterns/`.
- Import a UI SDK part directly when the registry has none, as the image cropper's, the date parts', the OTP input's, the Trigger Menu's and the File Input's.
- The registry's primitives import `cn` from its package, which the builds alias to `@/lib/cn`. So a class with one of the preset's names replaces the primitive's own when it passes through `className`.

## Compose

- Change an element with `render`, which is `render={<Link .. />}` in React, a `#render` slot in Vue and a `render` snippet in Svelte, and keep its semantics.
- Style from `data-slot` and the state attributes. Write `data-[selected]:`, since the shadcn variant expects a value that UI SDK doesn't set.
- A popup opens in the browser's top layer, without a portal or a `z-index`. Pass `container` when a form in a dialog must stay apart from the form around it.
- `ResponsiveDialog` is a bottom sheet under `sm` and a dialog above. A component that chooses by window reads `useIsBelow`.
- Name what has no visible label from the catalog: a range's thumbs, a search, a calendar's trigger, an editable cell.
- A disabled choice that must keep the focus is `aria-disabled`, with its reason where the user can reach it.
- A menu holds items, groups and separators. Put a search field with links in a popover.
- A danger dialog focuses its heading, any other its first field or its button, and the focus returns to what opened it, or to what took its place (P35).
- `announce` speaks what changed without the focus, and the layout calls `prepareAnnouncements` before the first one.
- Directions are logical (`ms-`, `end-`, `text-start`), and no provider is needed for them, for tooltips or for the nonce.

## Agents

UI SDK's skill ends each path with agent tools. Halogen's rule on them is in `halogen-components`, and until that phase no component passes `agent`.

## Report a defect

Follow the skill's `references/report-a-bug.md`: reproduce it with UI SDK's parts alone, compare the pin with the latest release, and search the project's issues. A defect of the registry's files belongs to shadcn/ui. Give the maintainer the title, the text, the reproduction and the search. The orchestrator files it. A workaround has a one-line comment with the issue, and a line below until a release fixes it:

- **A toast's height changes at once.** UI SDK up to 0.1.0-beta.26 can wait for a toast's height transition in an endless loop and freeze the page (vercel-labs/ui#2443). With the release that has the fix, the registry's `height 150ms` comes back to the three renderers' toast, and its assertion leaves `toasts.spec.ts`.

## Upgrade

1. Read the releases since the pin, and the workarounds [above](#report-a-defect) that they close.
2. Pin the same exact `@ui-sdk/core` in `packages/core` and every renderer, and the matching `@ui-sdk/react`, `@ui-sdk/vue` and `@ui-sdk/svelte`. Run `npm install`, which links the new skill.
3. Read the skill again, and the pages of the parts that changed.
4. Raise shadcn in core's manifest. Run its `add --diff` and take what it changes into React's primitives, keeping Halogen's classes, which `git log -p` on `components/ui/` shows. Carry the same into Vue's and Svelte's.
5. Adapt the callers through the public API, and delete each workaround with its test, its boot check and its line above.
6. Check Number Input again against what Halogen needs.
