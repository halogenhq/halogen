---
title: Element Contract
description: Host a custom element with its properties and events, and load the modules that applications and plugins add.
---

## Introduction

A custom element is an HTML tag with JavaScript behind it. Any renderer can show one, so a plugin that uses custom elements works in every panel. This page is the exact agreement between the element and the renderer.

If you want to write an element, start with [Custom Elements](../customization/custom-elements.md), which builds one step by step. Return here when you need a detail, or when you write a renderer yourself.

## Registering an element

An element has two names: the one that the server uses, and its tag. This code connects them, and says which file to load:

```ts {title="resources/js/halogen-extensions.ts"}
import { registerHalogenElement } from '@halogenhq/core/registry'

registerHalogenElement('StockLevel', 'shop-stock', () => import('./shop-stock'))
```

The file must call `customElements.define` with the same tag. The browser loads it when a page first shows the element.

A tag is in lowercase, has a hyphen and doesn't start with `halogen-`. The name can't be the name of a built-in component, and can't start with `Halogen/`. Components, elements and pages share their names, so register each name once. If you break one of these rules, the function throws an error.

## Properties

The renderer sets the data as properties of the element. It sets them before it adds the element to the page, and again when a value changes. It never creates the element again, so the user keeps their cursor.

Each kind of element receives its own properties:

| Kind | Properties |
|---|---|
| Field | `props`, `component`, `value`, `options`, `upload`, `controlId`, `describedBy`, `error`, `disabled`, `form` |
| Column | `props`, `column`, `value`, `record` |
| Entry | `props`, `component`, `value`, and `form` inside a form |
| Filter | `props`, `filter`, `value`, `labelId` |
| Layout | `props`, `component`, `slotNames`, and `form` inside a form |
| Widget | `props`, `widget` |
| Render hook | `props`, `recordKey` beside the buttons of a row, and `form` inside a form |
| Page | `props`, `pageTitle`, `maxContentWidth` |

`props` is the data that the developer sent from the server. `component`, `column`, `filter` and `widget` hold the settings that every part of that kind has, such as its name and label.

A field, column or entry without a value receives `null`. A filter without one receives `undefined`.

### Fields

The panel draws the label, the help text and the error around the field. The element connects its control to them:

- Set `controlId` as the `id` of the control, so that the label finds it.
- Set `describedBy` as its `aria-describedby`.
- If there is an `error`, mark the control as invalid.
- If `disabled` is `true`, disable it.

The element may give a text input the `halogen-input` class, from `@halogenhq/core/controls.css`, to make it look like the panel's own. The stylesheet of a renderer must therefore include this file.

A field may ask the server for more. `options.search(text)` finds options, which may have `props` of the field's own, and `options.labels(values)` returns the labels of values that are already chosen. `upload(file, { signal, onProgress })` sends a file and returns the [token](routes.md#uploads) to use as the value. These calls fail if the server's side of the field doesn't offer them.

### The form

An element inside a form gets it as `form`, with the type `HostForm` of core:

| Member | Does |
|---|---|
| `operation` | Is `create`, `edit` or `view`. |
| `get(name)` | Returns the value that a field shows. |
| `set(name, value)` | Writes a value as the user would, with the live updates that the field asks for. It leaves a field alone that is disabled, read-only, hidden or not in the form. |
| `subscribe(listener)` | Calls the listener after each change, until you call the function that it returns. |

In an item of a repeater or a builder, and in a layout that edits a related record, `form` is the form of that item or record. A renderer makes it with `hostForm(store)`. If an item moves, the renderer may set `form` again.

Some elements have a `form` of their own that can't be set, as form-associated elements often do. These don't get the panel's.

### Entries, filters and pages

The panel draws the label of an entry as well. A filter gets the ID of its label in `labelId`, for `aria-labelledby`. A page draws only its content, because the panel draws the title and the buttons at the top.

## Events

An element tells the panel about a change with an event. The event must bubble. This function sends what the user typed in a text field:

```ts
function sendValue(control: HTMLInputElement) {
    control.dispatchEvent(new CustomEvent('halogen-change', {
        bubbles: true,
        detail: control.value || null,
    }))
}
```

These are the events that the panel listens to:

| Event | From | `detail` |
|---|---|---|
| `halogen-change` | A field | The next value, or `null` when the field is empty. |
| `halogen-change` | A filter | An object with the values of the filter, or `undefined` to clear it. The list then loads again. |
| `halogen-layout` | A page | The `title`, the `breadcrumbs`, or both. A breadcrumb has a `title` and may have an `href`. |
| `halogen-visit` | Any element | The `url` of a page of the panel, which opens as an Inertia visit. An address outside the panel is an error. |

The panel also listens to `focusout`, which the browser sends by itself. It then knows that the user has left the field, and may [update the form](../forms/index.md).

Core has the names of the events as `HALOGEN_CHANGE`, `HALOGEN_LAYOUT` and `HALOGEN_VISIT`. A renderer calls `bindElement(tag, props, { form, onLayout })` with the props of its own component of that kind. It returns the `properties` and the `listeners` to put on the element, with the names from this page. It also calls `followElementVisits()` once when it starts, which opens the pages that the elements ask for.

## Where an element draws

Draw into the element itself and not into a shadow root. The label, the descriptions and the styles of the theme can't reach inside one. A library that uses a shadow root by default, such as Lit, has a [setting for this](../customization/custom-elements.md#using-a-library).

Add your listeners in `connectedCallback` and remove them in `disconnectedCallback`. When a property changes, change only what is different. Keep the focus and the selected text.

### Printing one part

Give a part of the element the `halogen-prints-alone` class, and the browser prints that part and nothing else of the page. The rules are in `@halogenhq/core/preset.css`, which the stylesheet of a renderer includes.

### Layouts

A layout is the exception, because it places content that isn't its own. It has an open shadow root with one slot for each name in `slotNames`. The renderer draws the children in the element and gives each one its slot: `child-0`, `child-1` and so on. In core, `layoutSlot(index)` returns the name.

## Asset modules [#asset-module-contract]

An asset module is a JavaScript file that registers components, elements, pages or icons. The server says which modules a panel has. For example, this one registers a page:

```ts {title="resources/js/reports.ts"}
import { registerHalogenPage } from '@halogenhq/core/registry'

registerHalogenPage('StockReport', () => import('./stock-report'))
```

A renderer finds the modules in `panel.assetModules`. Each one has a `url`, and may have lists of its `components`, `pages` and `stylesheets`.

### Choosing the modules

A module is written for one renderer, or for custom elements. A plugin may bring both. If it has a module for the renderer of this panel, the server uses that one and leaves out the plugin's elements. Otherwise it uses the elements. Each choice must therefore register everything that the plugin shows.

A module of the application must fit the renderer of the panel, or hold custom elements. A module for another renderer stops the start.

### Listing the names

On the server, a module lists the components and pages that it registers. The application doesn't start in these cases:

- A component or page that the panel shows isn't in any list.
- Two modules of the panel list the same name.
- A component that a plugin shows isn't in a module of that plugin. A module of the application can't stand in for it.

A module also names the [version of the schema](schema.md#versioning) that it was built for. A plugin must do so. An application may leave it out, since it is built together with its panel. If the version differs from the panel's, the application doesn't start.

### Loading a module when it is needed

A module of the application loads on every page, also when it lists names. So does a module of a plugin without lists. If a module of a plugin lists its components or pages, it only loads on a page that shows one of them. An icon or an extension of the rich editor may be needed anywhere, so a plugin puts it in a module without lists.

In a renderer, `modulesOf(page)` returns the modules of a page, and `loadAssetModules` loads them with their stylesheets. Wait for both before you draw the page.

A component may also arrive later, with a prop that loads after the page. Before you report it as missing, call `moduleLoading`. It returns the promise of a module that is still on its way.

### Where the files are

An application's module is a file under `public`, such as `/build/halogen-extensions/halogen-extensions.js`. Write the path from the root, without a query or a `#`. A plugin embeds its files in its package, and the server serves them under `/vendor/{namespace}/`.

A namespace holds letters, digits, dots, underscores and hyphens. It can't start with a dot, and `halogen` and names that start with `halogen-` are taken.

### Building with Vite

You may write a module by hand and serve it as it is. If you build it, use these settings:

- Build in library mode, as an ES module, into a folder of its own. Vite empties the folder first.
- Leave the [shared packages](renderer-contract.md#the-import-map) out of the build. If a module brings its own copy of the registry, the panel never sees what it registers.
- Bundle every other package that you import, such as Lit. The panel has no address for it, so an import of its name fails in the browser.
- Replace `process.env.NODE_ENV` with `"production"` using `define`. Vite leaves it in a library's build, and a browser has no `process`.
- If a package loads a shared one with `require`, list the shared packages in Vite's `esmExternalRequirePlugin` instead of `rolldownOptions.external`. It turns the call into an `import`.
- Keep the name of the entry the same in every build. Let Vite put a hash in the names of the other files.
- Write `manifest.json` beside the entry.

The panel reads the manifest when it starts, and checks that the entry and every file it imports are there. Without a manifest, it only notices a change in the entry itself. If you change another file, a browser may keep the old one.

Browsers keep these files, so each address must change with its content. The panel adds a hash to the address of the entry. For the other files of an application, the hash that Vite puts in the name is enough. For the files that a plugin embeds, the panel adds a hash to each address.

After you deploy other files, restart the application. While `APP_DEBUG` is on, the panel reads the files under `public` again on each request, so you don't need to.

### When something is missing [#failure-behavior]

The application doesn't start if the entry or a file that it imports is missing, or if the manifest is broken or belongs to another entry. If you see this error during a build, let Vite write to another folder and swap the folders afterwards.

A module may still fail in the browser, for example when the network is gone. The rest of the page must keep working:

- In place of a component, show a short notice. In place of a page, show the notice inside the panel.
- Do the same when a component throws an error. Give both notices a button to try again, and pass the error to `reportFailure`, so the console and the application's error tracker get it.
- Write the notice with `describeMissing`. It says whether the module failed to load, didn't register the name, or was never added to the panel.
- If only a stylesheet fails, draw the component without it.

If you see such a notice while you work, compare the name in the browser with the one on the server. They must be the same, letter for letter. Then check that the files are deployed.
