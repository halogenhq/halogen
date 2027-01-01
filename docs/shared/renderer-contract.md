---
title: Renderer Contract
description: Build the files that a panel expects from a renderer, and draw its pages so that everyone can use them.
---

## Introduction

A panel makes a few promises to its users, whichever renderer draws it. Pages open fast, a draft isn't lost, and the keyboard reaches everything. This page lists what your renderer must do to keep them.

It has two parts. The first is about the files that you build and how the server loads them. The second is about the code in the browser. If you haven't started yet, read [Building a Renderer](index.md) first.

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

If your renderer also [draws on the server](#render-on-the-server), build that script into another folder.

### Page files

Keep the source of each page in one folder, under the name of its component. If the folder is `src/pages`, the page `Halogen/Resources/Index` is `src/pages/Resources/Index.tsx` in React, `Index.vue` in Vue and `Index.svelte` in Svelte. You tell the server the folder and the ending. It then finds the page in the manifest and lets the browser load it early.

### Compressed files

You may put a Brotli copy beside a file, such as `app.js.br` beside `app.js`. A browser that accepts Brotli receives the copy. Leave the copies out of the manifest, and always ask for the original name. Without a copy, the server compresses the file on each request.

The server adds `Vary: Accept-Encoding` and a weak `ETag` to these files. If the browser sends that tag back and nothing changed, the answer is `304` without a body.

## The first page

The server writes the HTML document, with the data of the page for Inertia. What your script does depends on where the page is drawn:

- **In the browser.** `#app` is empty, and a simple outline of the panel shows while your script loads. It has the page's title where a prop holds one. Mount your application in `#app`, and the outline goes away.
- **On the server.** `#app` already holds the page and has `data-server-rendered`. Hydrate it, and don't draw it again. There is no outline.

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

The server tells the browser what to load before your script asks for it. First come the [messages](catalog-and-icons.md), then the files of the entry and of the page that opens. The files of the other pages follow when the browser is idle. These pages aren't among them: every page under `Halogen/Auth/` and `Halogen/OAuth/`, `Halogen/Error`, and the pages of screens.

When the error page opens first, the server only names the files of the entry. Your code then chooses the layout, because a guest and a user see a different one.

Import each page on demand. While a page loads, you may start loading the controls that it shows.

## The import map

Applications and plugins may add their own JavaScript to the panel. If it brought another copy of core or Inertia, their components would talk to the wrong one. The server therefore writes an import map, which leads each of these names to a file of your bundle:

| Import | File |
|---|---|
| `@halogenhq/core` | `runtime/halogen-core.js` |
| `@halogenhq/core/registry` | `runtime/halogen-core-registry.js` |
| `@inertiajs/core` | `runtime/inertia-core.js` |
| `@tiptap/core` | `runtime/tiptap-core.js` |

Add the packages of your framework to the list, with the ones that its compiler imports. These are the packages that Halogen's own renderers add:

| Renderer | Imports |
|---|---|
| React | `react`, `react/jsx-runtime`, `react-dom`, `@inertiajs/react`, `@halogenhq/react` |
| Vue | `vue`, `@inertiajs/vue3`, `@halogenhq/vue` |
| Svelte | `svelte` and its own modules, such as `svelte/store` and `svelte/internal/client`, `@inertiajs/svelte`, `@halogenhq/svelte` |

Nothing else is shared, so a component imports the panel's controls from the renderer's package and not from the library behind them.

The map is only on a page when the panel has modules. It must come before every script.

## Rendering on the server [#render-on-the-server]

By default, the browser draws every page. A panel may also draw the first page on the server, if your renderer has a script for it. This is one file for Node, such as `ssr.js`, which needs no other package. It exports two functions, `serve` and `render`.

The file is large, and most panels don't use it. Keep it out of the folder that the server embeds. An application that wants it then asks for it, through a feature or a package of its own.

`serve` starts Inertia's server, which the application asks for each page:

```js
import { serve } from './ssr.js'

await serve({ host: '127.0.0.1', port: 13714 })
```

These are also the defaults. The server answers anyone who can reach it, so keep it on the same machine or on a private network.

`render` draws one page without a server. It takes the page of Inertia:

```js
import { render } from './ssr.js'

const answer = await render(page)

if (answer === null) {
    // The browser draws this page.
} else {
    const { head, body } = answer
}
```

Return `null` when the browser should draw the page: for a login, consent, error or screen page, for a page from another build than yours, and when drawing it fails.

The application writes a file named `halogen.json` beside it. `messages` holds the catalogs by their address, and `versions` the version of the files of each panel.

Follow these rules when you draw on the server:

- Never share data between two requests, and don't write props to a log.
- Leave a placeholder for an editor or for a component of the application. The browser draws them.
- Draw the same page first in the browser. Only then use what the browser knows, such as the width of the window, the clock and the user's stored choices.
- Keep the form `inert` until hydration finishes, so users don't lose what they type.

## Sending requests [#requests]

Core has functions that keep the session and the order of requests right. You need to connect them to Inertia, and to use them for your own requests.

Give Inertia `visitOptions` as its default options. This function adds two headers:

- **`X-Halogen-Save-Session`** goes on every request that writes, and on a visit of the user that loads a part of the page, such as a filter. The server then keeps the session and its [messages](routes.md#flash-and-errors). A reload in the background has no such header, so an unused session can end.
- **`X-Halogen-Tab`** names the browser tab on every visit. Two tabs may save at the same time, and the server uses the name to give each its own messages and errors.

If a request is redirected, keep both headers.

### Confirming the user

An action with `requiresPasswordConfirmation` runs only for a user who confirmed recently who they are. The actions and forms of core ask before they send the run, at `passwordConfirmationUrl` of the [`panel` prop](page-props.md). Your renderer draws the question, in a dialog beside the page and above whatever is open. Read it with these functions:

```ts
import { getConfirmation, subscribeToConfirmation } from '@halogenhq/core/password-confirmation'
```

`getConfirmation` returns the question, whose methods answer that question alone. Key the dialog's content by its `id`, so that each question starts empty.

| Member | Use |
|---|---|
| `confirmation` | The props of the [`ConfirmPassword` page](page-props.md#account-pages), so both may use one component |
| `open`, `loading` | Whether the dialog is open, and whether another way to confirm is loading |
| `accept(status, notify)` | Call it with the response's status when the answer succeeds. A `201` sends the run |
| `refuse(failure, notify)` | Call it with any failure other than a `422`, whose errors you show beside the field |
| `choose(provider, notify)` | Shows another of the user's factors |
| `resend(notify)` | Sends another code |
| `dismiss()` | Closes the dialog, and nothing runs. Leaving the page does the same |

Post the answer to `confirmation.url` as JSON, with Inertia's `useHttp`.

If you send the run of an action yourself, wrap it in `confirmFirst(action, run, { onWaiting, signal })`. `onWaiting` tells you whether to disable the trigger, and `signal` gives the question up when the modal that asked closes. Without a `passwordConfirmationUrl`, it sends the run at once, and the server leads the user to the page.

### Writing and reloading

A reload that starts before a save may bring back old values. Call `trackVisits` once when your renderer starts. It counts the visits and writes that are on their way, and the other functions read this count. This function changes a record and later loads its row again:

```ts
import { afterVisits, afterWrites, yieldToWrites } from '@halogenhq/core'
import { router } from '@inertiajs/core'

export async function ship(url: string) {
    await afterVisits()
    router.post(url)
}

export async function refresh() {
    await afterWrites()
    router.reload(yieldToWrites({ only: ['records'] }))
}
```

- `afterVisits` waits until no visit is on its way. Call it before a write.
- `afterWrites` waits until no write is on its way. Call it before a reload.
- `yieldToWrites` cancels the reload when a write starts, because its answer would be out of date. Ask again after the write.

A search for options, an upload and a request to listen to a channel don't have to wait.

### When the session ends

A request then answers `401`. `followSession` takes care of it. If a form has unsaved changes, the page stays as it is, and a toast offers to log in in another tab. The user may then save their draft. Without unsaved changes, the page leads to the login.

Leave a `401` to this function, also in a visit that handles other errors itself.

### When the user is idle

A panel may log out a user who does nothing for a while. The [`panel` prop](page-props.md) then has `idleTimeout`, in seconds. It may also end a login after a set time, and then has `loginSecondsLeft`. `@halogenhq/core/idle` reports what the user does, keeps the tabs of the browser together and asks the server for the time left. Your renderer draws the question:

```ts
import { followIdle, getIdleState, goOn, logOut, stayLoggedIn, subscribeToIdleState } from '@halogenhq/core/idle'
```

Call `followIdle` once the frame of the panel shows in the browser, and the function that it returns when the frame goes away. Do this in a panel without a limit too, since the user's work there may count for another panel. Then draw the `phase` of `getIdleState`:

| Phase | Draw |
|---|---|
| `active` | Nothing |
| `warning` | A dialog above everything, with `secondsLeft`. If `unsaved` is true, say that unsaved changes are lost. Its buttons call `stayLoggedIn` and `logOut`, and Escape calls `stayLoggedIn`. If `endsAnyway` is true, say that the login is about to end, and call `goOn` in place of `stayLoggedIn`, which closes the dialog |
| `checking` | A cover over the whole window while the page asks whether the login still stands, such as after the computer slept |

Announce the time as the dialog opens and once more at 20 seconds, and not each second. The page leaves for the login by itself.

The [`Login` page](page-props.md#account-pages) has `idleTimeout` or `hasExpired` after such a logout. Say above the form why the user was logged out.

### When the server doesn't answer

While the application restarts, a proxy in front of it, such as Nginx, answers with an error page of its own. Call `followGateway` once when your renderer starts. Such a request then fails with Inertia's `networkError` event, as it does when the connection is lost. An error that your application answers itself still shows its message.

When a page doesn't load because of this, keep the one that the user has and show a toast with a button to try again. The form of a record says beside its own buttons that no answer came. For any other write, such as an action or a login, show a toast without a button to try again, as the server may have done it already. Say nothing about a reload in the background. Show these toasts on the account pages as well.

### When the server is updated

A page that is open during a release may ask for a script that is gone. Call `followVersion` once when your renderer starts, and give it the function that shows a toast. When a part doesn't load, it asks the server for its version. If the version is another one, a toast offers to reload the page. It never reloads by itself.

`isPanelUpdated` then answers `true`, and `subscribeToPanelUpdate` tells you when this changes. In place of a part that didn't load, show the text of `describeUpdate` and a button that reloads the page, because trying again can't help.

## Drawing the panel

Your renderer must draw every built-in component in each of its states. The [test suites](index.md#frontend-conformance) check this for you. They can't check everything, so keep these rules in mind:

- **Follow the container, not the window.** A form may sit in a narrow modal on a wide screen.
- **Respect how props arrive.** Some are [sent once, late or on request](page-props.md#when-the-props-arrive). Show a placeholder until they come.
- **Keep the rest working.** If the content of a page throws an error, show a message in its place, with a button to try again. The menu around it stays. A component of the application gets a [notice](element-contract.md#failure-behavior) of its own.
- **Show that something happens.** If another page takes longer than 300 milliseconds, show its outline. `watchSlowVisits` tells you when. Lay the outline over the page that the user leaves and keep that page's height, so that Back returns to the same place.
- **Write the text in the user's language** from the first moment. Follow a change of language as well.
- **Only show what the server sent.** If a column is missing from a record, the user may not see it.
- **Keep the CSS hooks and tokens.** [Themes](../customization/design-tokens.md) depend on them.

### Render hooks

A [render hook](../customization/render-hooks.md) puts a component of the application at a place of the panel. Each one may be limited to some pages or resources. Compare `pages` with the name of the Inertia page, and `resources` with the slug of its resource.

If a hook has a `propsKey`, give it the props under that key. For `contentBefore`, `pageHeaderHeadingBefore`, `pageHeaderHeadingAfter` and `formStart`, they are in `pageHookProps`, which comes with the page. For any other hook, ask for `renderHookProps` when it shows. If its component can't load, show a [notice](element-contract.md#failure-behavior) in its place.

## Accessibility [#accessibility]

The panel aims for WCAG 2.2 at level AA, with one exception that you should know about: the [edge of a field](#boundaries) has less contrast than the guidelines ask for. Don't claim that a panel meets level AA in full without changing it. Many people use it all day, some with a keyboard or a screen reader, so treat this as a part of every component.

### Names and descriptions

Every control needs a name that a screen reader can read. A button with only an icon takes the name of its action. An image needs a text, unless it is only decoration.

Connect the help text and the error to their control. Pass `controlId`, `describedBy`, `error` and `disabled` to a component of the application, so that it can do the same. A [custom element](element-contract.md#fields) receives them under the same names.

Never use color alone to say something. Put a text beside it.

### Boundaries

Draw the edge of an unchecked checkbox, radio or switch in `--control`, which has a contrast of 3:1 or more with the surface around it. Nothing else shows where such a control is.

The edge of a field is softer. The panel draws it in `--input`, which has a contrast of 1.8:1 with a card in light mode and 2.3:1 in dark mode. That is below the 3:1 of [success criterion 1.4.11](https://www.w3.org/WAI/WCAG22/Understanding/non-text-contrast.html). A theme may [make it stronger](../customization/design-tokens.md#strengthening-the-edge-of-a-field).

If the user asks their system for more contrast, every edge must reach 3:1. The tokens do this for you.

### Focus

- Offer **Skip to content** as the first link of the page.
- After a visit, move the focus to the content.
- After a refused save, move it to the first field with an error.
- Keep the focused control visible, also below a bar that sticks to the edge.
- Keep the focus inside a dialog, and return it to the button that opened it.

### Keyboard and pointer

A user must be able to work menus, tabs, selects and the order of rows from the keyboard. If something can be dragged, offer another way to move it with single clicks or taps: a list field has buttons beside each handle, and a row of a table has **Move up** and **Move down** in its menu. Never move the cursor while a user is typing.

The panel has [shortcuts](../panels/command-palette.md#keyboard-shortcuts) that work in every renderer.

### Changes on the page

Announce what a user can't see happening: that a list loads, how many results a search found, what is selected, which value was refused, and where a moved row went.

### Checking your work

Try the panel with real content, in light and dark mode. Check the contrast, zoom in, make the window narrow and ask your system for less motion. Then use a few pages with a screen reader. No automatic test replaces this.
