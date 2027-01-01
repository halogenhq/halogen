# Pages, the shell, toasts and shortcuts

This names React's files. Vue and Svelte have them at the same path, as [the renderers](../SKILL.md#the-renderers) says.

## Pages and the shell

The layout stays mounted across visits, with the sidebar's scroll, groups and focus.

- **A page resolves** with the panel's asset modules and the code of the render hooks that paint with it. `renderHooksOn(page)` picks the hooks by page and resource. Its layout is an import of its own, so the manifest lists it and the backends preload it. Only the error page's is chosen as it resolves.
- **A hook with `propsKey`** above the page's content (`isAboveContent`) gets its props with the page, in `pageHookProps`. Any other gets them from the optional `renderHookProps`, once it scrolls into view.
- **An error page** draws in the layout for a member, and alone for a guest.
- **A slow visit** to another page shows a skeleton after `SLOW_VISIT_DELAY`, headed by the label of the navigation's item when it goes to one. The skeleton sticks over the page that the visit leaves, which turns invisible and keeps its height: in a shorter document the browser would scroll up, and Inertia would save that place for Back. `awaitsAnotherPage` leaves out prefetches, partial reloads and writes.
- **What the pages share** has contexts of its own in `lib/panel-context.tsx`: `usePanel`, `useAuth`, `useLocale` (which `useTranslator`, `useTimeZone` and `useFormattingLocale` read) and `usePlace`. `usePage` renders its component on every response, so it is for a prop that no context holds.
- **`PanelProvider`** provides them in React, in both layouts and around a page without one, and keeps the identity of what a response brings unchanged (`useKept`, over core's `keepSame`).
- **The shell's parts** are memoized, and take what they show. `app-layout-renders.test.tsx` counts their renders, with and without an assistant.
- **The focus** moves to the new page's heading, and to the same page's once it draws again without what had the focus (`use-route-focus.ts`, on core's `watchLandings`).
- **A part that goes with the focus in it** gives it to what takes its place: `focusList` and `focusNeighbour` of core's `./table`, `focusMessage` of `./discussions` and `holdFileFocus` of `./upload`.
- **The sidebar** docks at the panel's breakpoint, which `use-shell-sidebar.ts` decides, since the registry's is fixed. `navigationPlace` says where the navigation goes. `ShellSidebarProvider` collapses it below `xl` while the side panel is docked, unless the user opens it, and gives back the user's own choice as the panel closes.
- **The page's name** shows in the top bar once its heading has scrolled under it, where the sidebar is hidden (`use-scrolled-past.ts`). It is hidden from assistive technology, which has the heading.
- **A phone's page header** keeps the actions on the title's line (`useFoldsActions`): a list's main action stays, a record's share one menu, and a lone action stands by the title in its own style while it fits.
- **The palette** is in the layout's own code, never a lazy part: a letter typed after its shortcut has no field until it draws. It finds the user's and the tenant's menus once the user types. `use-user-menu.ts` and `use-tenant-menu.ts` run them for the menus and the palette alike.
- **Sticky parts** sit at `--sticky-offset`, so that the focus is never under a bar, and a table's rows scroll clear of its header by `--table-head-height`.
- **Links** are prefetched with `linkCacheTags`, and a write invalidates `resourceCacheTag(slug)`. A link of the shell to a page of the panel is a `PanelLink`, which opens a list or a dashboard on the [query that the browser remembers](lists.md#the-query).
- **Deferred props** have a skeleton of their size. `WhenShown` loads a widget or a relation manager in view, once, after a write in flight.
- **A simple resource's modal** is the prop `recordModal`, which a partial reload with `RECORD_MODAL_VISIT` asks for, so that the list stays. An action's modal, a row's expansion and a record's preview are JSON under the record's URL instead.

### The side panel

`components/patterns/side-panel.tsx` is the place beside the page, at its end side, which one owner takes at a time: the assistant or a record's discussion. It lives in the persistent layout, so it stays open from page to page while its owner does.

- **An owner** calls `useSidePanel(id, { title, description })`, which gives `open`, `close`, `isOpen` and a `portal` for its content, and closes the panel as the owner unmounts. `useIsSidePanelOpen(id)` is for a trigger's `aria-expanded`.
- **From the sidebar's breakpoint up it docks** as a named region, and the page, which follows its container, takes the rest. The page's element stays as it is as the panel opens and closes, so nothing of the page mounts again.
- **Below it the panel covers the page** as a non-modal dialog, with no backdrop, whose first focus is its heading.
- **The focus** goes to the panel's heading as it opens, and back to what opened it as it closes.
- **Its width** follows `sidePanelHandle` of `./side-panel`: a separator that the arrows, Home and End move, reversed right to left, and the pointer drags. `side-panel-handle.tsx` draws it in a chunk that loads with the first docked panel. The browser keeps the width by user and panel.

## Toasts and shortcuts

- **`toast()`** of `lib/toast.ts` mounts the toaster with the first message and resolves once it is shown. One with an `id` takes the place of the toast that shows under it, and `dismissToast(id)` closes that. `app.tsx` shows every toast that a visit flashed, in order.
- A toast that offers Undo deletes the undo on the server when it closes unused (`forgetUndo`).
- **Shortcuts** go through `useKeyBindings`, in UI SDK's syntax, so that the sheet and the palette list them. A row's binding runs for the focused row. A header's action without a shortcut is in the palette alone (`useHeaderKeyBindings`). The user can turn single keys off (WCAG 2.1.4).
- **What changes without the focus** is announced with `announce`, in the panel's locale. The assistant announces a finished answer and a waiting proposal once each, never each word. A `role="status"` that mounts with its text stays unheard, so announce that first text.
