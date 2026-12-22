---
title: Renderer Contract
description: Build the files that a panel expects from a renderer, and draw its pages so that everyone can use them.
type: reference
related:
  - shared/index
  - shared/page-props
  - shared/element-contract
  - customization/design-tokens
---

## Introduction

A panel makes a few promises to its users, whichever renderer draws it. Pages open fast, a draft isn't lost, and the keyboard reaches everything. This page lists what your renderer must do to keep them.

It has two parts. The first is about the files that you build and how the server loads them. The second is about the code in the browser. If you haven't started yet, read [Introduction](index.md) first.

## Bundle files

Build your renderer into one folder. The server embeds it and serves it under `/vendor/halogen-{id}/`, where `{id}` is the short name of your renderer. Load every script and font from there.

These files must be in it:

| File | Holds |
|---|---|
| `app.js` | The entry, which starts Inertia. |
| `app.css` | The styles of the panel. A theme replaces this file. |
| `fonts.css` | The fonts, in a file of their own because a theme keeps them. |
| `manifest.json` | Vite's list of the files, with what each one imports. |
| `version.json` | The version of the schema that you built for, such as `{"schema":1}`. |

Take the number in `version.json` from `VERSION` in `@halogenhq/core`. If it isn't the version of the server, the application doesn't start. It doesn't start either when one of these files or a [shared module](#the-import-map) is missing.

If your renderer also [draws on the server](#render-on-the-server), add `ssr.js`.

### Page files

Keep the source of each page in one folder, under the name of its component. If the folder is `src/pages` and your files end in `tsx`, the page `Halogen/Resources/Index` is `src/pages/Resources/Index.tsx`. You tell the server the folder and the ending. It then finds the page in the manifest and lets the browser load it early.

### Compressed files

You may put a Brotli copy beside a file, such as `app.js.br` beside `app.js`. A browser that accepts Brotli receives the copy. Leave the copies out of the manifest, and always ask for the original name. Without a copy, the server compresses the file on each request.

## The first page

The server writes the HTML document. It holds the page for Inertia, an empty element with the ID `app`, and a simple outline of the panel that shows while your script loads. Draw into `#app`, and the outline goes away.

Keep the language, the direction and the brand colors that the server set on the document. If you add a style or a script yourself, give it the nonce from `cspNonce`, or the browser refuses it.

### The order of the styles

Later styles win over earlier ones, so the server loads them in this order:

1. `fonts.css`
2. `app.css`, or the theme that replaces it
3. The presets of a theme, in the order that the application added them
4. The styles of the [modules](element-contract.md#asset-module-contract) that the page uses
5. The stylesheets of the panel

A module that loads later puts its styles before the element `<meta name="halogen-module-stylesheets">`. Leave this element where it is. The panel's own styles then stay last.

### Loading pages early

The server tells the browser what to load before your script asks for it. First come the [messages](catalog-and-icons.md), then the files of the entry and of the page that opens. The files of the other pages follow when the browser is idle. The login, consent, error and screen pages aren't among them.

Import each page on demand. While a page loads, you may start loading the controls that it shows.

## The import map

Applications and plugins may add their own JavaScript to the panel. If it brought another copy of core or Inertia, their components would talk to the wrong one. The server therefore writes an import map, which leads each of these names to a file of your bundle:

| Import | File |
|---|---|
| `@halogenhq/core` | `runtime/halogen-core.js` |
| `@halogenhq/core/registry` | `runtime/halogen-core-registry.js` |
| `@inertiajs/core` | `runtime/inertia-core.js` |
| `@tiptap/core` | `runtime/tiptap-core.js` |

Add the packages of your framework to the list. The React renderer adds `react`, `react/jsx-runtime`, `react-dom`, `@inertiajs/react` and `@halogenhq/react`. Nothing else is shared, so a component imports the panel's controls from the renderer's package and not from the library behind them.

The map is only on a page when the panel has modules. It must come before every script.

## Rendering on the server [#render-on-the-server]

By default, the browser draws every page. A panel may also draw the first page on the server, if your bundle has an `ssr.js`. This is one file for Node, which needs no other package. It exports two functions:

| Export | Does |
|---|---|
| `serve({ host, port })` | Starts Inertia's server. The default address is `127.0.0.1:13714`. |
| `render(page)` | Returns `{ head, body }`, or `null` to leave the page to the browser. |

The application writes a file named `halogen.json` beside it. `messages` holds the catalogs by their address, and `versions` the version of the files of each panel.

Follow these rules when you draw on the server:

- Never share data between two requests, and don't write props to a log.
- Leave a placeholder for an editor or for a component of the application. The browser draws them.
- Draw the same page first in the browser. Only then use what the browser knows, such as the width of the window, the clock and the user's stored choices.
- Keep the page from being used until your script is ready. Otherwise the user types into a form that nobody follows.

## Sending requests [#requests]

Core sends requests in the right order. You need to connect it to Inertia, and to use it for your own requests.

Give Inertia `visitOptions` as its default options. It adds the header `X-Halogen-Save-Session` to requests that write and to some that load a part of a page. The server then keeps the session and its [messages](routes.md#flash-and-errors). A reload in the background has no such header, so an unused session can end. If a request is redirected, keep the header.

### Writing and reloading

A reload that starts before a save may bring back old values. So follow this order, as `trackVisits` and `afterWrites` do:

- Before a write, wait for the visits that are on their way.
- Before a reload, wait for the writes.
- When a write starts, cancel the reloads whose answer would be out of date.

A search for options, an upload and a request to listen to a channel don't have to wait.

### When the session ends

A request then answers `401`. `followSession` takes care of it. If a form has unsaved changes, the page stays as it is, and a toast offers to log in in another tab. The user may then save their draft. Without unsaved changes, the page leads to the login.

Leave a `401` to this function, also in a visit that handles other errors itself.

## Drawing the panel

Your renderer must draw every built-in component in each of its states. The [test suites](index.md#frontend-conformance) check this for you. They can't check everything, so keep these rules in mind:

- **Follow the container, not the window.** A form may sit in a narrow modal on a wide screen.
- **Respect how props arrive.** Some are [sent once, late or on request](page-props.md#when-the-props-arrive). Show a placeholder until they come.
- **Show that something happens.** If another page takes longer than 300 milliseconds, show its outline. `watchSlowVisits` tells you when.
- **Write the text in the user's language** from the first moment. Follow a change of language as well.
- **Only show what the server sent.** If a column is missing from a record, the user may not see it.
- **Keep the CSS hooks and tokens.** [Themes](../customization/design-tokens.md) depend on them.

### Render hooks

A [render hook](../customization/render-hooks.md) puts a component of the application at a place of the panel. Each one may be limited to some pages or resources. Compare `pages` with the name of the Inertia page, and `resources` with the slug of its resource.

If a hook has a `propsKey`, ask for `renderHookProps` when it shows, and give it the props under that key. If its component can't load, show a [notice](element-contract.md#failure-behavior) in its place.

## Accessibility [#accessibility]

The panel aims for WCAG 2.2 at level AA. Many people use it all day, some with a keyboard or a screen reader, so treat this as a part of every component.

### Names and descriptions

Every control needs a name that a screen reader can read. A button with only an icon takes the name of its action. An image needs a text, unless it is only decoration.

Connect the help text and the error to their control. Pass `id`, `ariaDescribedBy`, `error` and `disabled` to a component of the application, so that it can do the same. A custom element receives them as [other names](element-contract.md#properties).

Never use color alone to say something. Put a text beside it.

### Focus

- Offer **Skip to content** as the first link of the page.
- After a visit, move the focus to the content.
- After a refused save, move it to the first field with an error.
- Keep the focused control visible, also below a bar that sticks to the edge.
- Keep the focus inside a dialog, and return it to the button that opened it.

### Keyboard and pointer

A user must be able to work menus, tabs, selects and the order of rows from the keyboard. If something can be dragged, offer another way to move it. Never move the cursor while a user is typing.

The panel has [shortcuts](../panels/command-palette.md#keyboard-shortcuts) that work in every renderer.

### Changes on the page

Announce what a user can't see happening: that a list loads, how many results a search found, what is selected, which value was refused, and where a moved row went.

### Checking your work

Try the panel with real content, in light and dark mode. Check the contrast, zoom in, make the window narrow and ask your system for less motion. Then use a few pages with a screen reader. No automatic test replaces this.
