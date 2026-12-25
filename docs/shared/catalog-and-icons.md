---
title: Catalog & Icons
description: Load the translated messages of a panel, fill in their placeholders, and draw the icons that the server names.
type: reference
related:
  - shared/page-props
  - shared/javascript-packages
  - shared/renderer-contract
  - panels/languages
---

## Introduction

The server doesn't send the words of the buttons with each page. It sends the address of a file that holds them, called the catalog. In the same way it sends the name of an icon, with its drawing beside the data.

Three props say how to write for this user:

| Prop | Use it for |
|---|---|
| `panel.locale` | The language of the text. |
| `panel.formattingLocale` | How numbers, money and dates look. |
| `panel.timezone` | The time zone of dates and times. |

## Loading the catalog [#the-catalogs-module]

`panel.catalogUrl` is the address of a JavaScript module, such as `/admin/lang/vi.js?id=3f2a9c41d07be586`. Its default export is one object with a message for each key.

Load it before you draw the page. Otherwise the user sees the keys for a moment:

```ts {title="src/prepare.ts"}
import { loadCatalog } from '@halogenhq/core'

await loadCatalog(page.props.panel.catalogUrl)
```

You may call `loadCatalog` on every visit. It loads each address once, and tries again on the next visit if the network failed.

Halogen has messages in [English](https://github.com/halogenhq/halogen/blob/main/packages/core/lang/en.json) and [Vietnamese](https://github.com/halogenhq/halogen/blob/main/packages/core/lang/vi.json). An application may [change them or add a language](../panels/languages.md). The server puts these together, so the catalog always has every key. It starts with the English messages, then adds what the application changed for every language, and then the messages of this language. The last one wins.

### Caching

The `id` in the address changes when a message changes, so a browser may keep the file:

| Request | Answer |
|---|---|
| With the current `id` | The catalog. The browser may keep it for a year. |
| Without an `id`, or with an old one | The current catalog. The browser must ask again next time. |
| With an `If-None-Match` that still matches | `304`, without a body. |
| For a language that the panel doesn't have | `404` |

A catalog has a weak `ETag` and `Vary: Accept-Encoding`. Anyone may read it, since it holds no data of a user.

## Showing a message

`translator` returns a function that reads the catalog of a page. Give it a key, and a value for each placeholder:

```ts
import { translator } from '@halogenhq/core'

const t = translator(page.props)

t('controls.results', { count: 1 }) // 1 result
```

A placeholder starts with a colon, such as `:name`. All of them are replaced at once, so a value that contains `:name` stays as it is. If you leave a value out, the placeholder stays in the text. If the key doesn't exist, you see the key itself.

### Singular and plural

A message may have a form for each number. In English, `controls.results` has `controls.results.one` and `controls.results.other`. Use the key without the ending, and pass the number as `count`. The function takes the first of these that exists:

1. The key exactly as you wrote it.
2. The key with the form that the language needs for this number, such as `.one`.
3. The key with `.other`.

### Other languages

These functions help with the rest of the page:

- `directionOf(t)` returns `ltr` or `rtl`. Set it on the document, because it comes from the message `layout.direction`.
- `localeName` returns the name of a language in that language, such as "Tiếng Việt". Use it in a menu of languages.

If a visit changes the language, change the `lang` and `dir` attributes of the document too.

## Icons [#icons]

The server names an icon in one of two ways. A name such as `truck` is a [Lucide](https://lucide.dev/icons) icon. A name that starts with `custom:` belongs to the application, to a plugin or to an icon set. An icon set starts its names with its own ID, as in `custom:brands-github`.

The contract lists every Lucide name of the release that Halogen uses, and `LUCIDE_VERSION` in core has its number.

### Finding the drawing

The drawings are beside the names, in `iconNodes`. The panel, the menu, a resource, a widget and a toast each have their own. The rows of a table have theirs in `recordIconNodes`. A map holds each drawing once, but the same drawing may be in several of them.

Keep the drawings for the pages that follow, because Inertia doesn't send every prop again. `keepPageIconNodes` does this for a page, and `keepIconNodes` for a toast or a JSON answer. An icon that only a [module](element-contract.md#asset-module-contract) registers has no drawing from the server.

To draw an icon, look for it in this order:

1. The drawings that you kept, with `iconNode(name)`.
2. For a `custom:` name, the icons that a module registered with `registerHalogenIcon`. Look for the name without `custom:`, after the page is ready in the browser.

If neither has a drawing, keep the place of the icon empty and call `reportUndrawnIcon(name)`, which writes the name to the console once. The server draws every name that it sends, so this is a name that only a component in the browser gives. That component should import the icon from the Lucide package of its framework:

```tsx
import { TruckIcon } from 'lucide-react';

<TruckIcon aria-hidden="true" />
```

An icon beside a text needs no name of its own, so hide it from screen readers. A button with only an icon needs a label.

### Changing the panel's own icons

The panel draws some icons itself, such as the bell. An application may choose another icon for each of these places, and `panel.icons` holds its choices:

| Place | Keys |
|---|---|
| Menu | `dashboardNavigationItem`, `sidebarGroupCollapseButton` |
| Bell | `topbarOpenDatabaseNotificationsButton` |
| User menu | `themeSwitcherLightButton`, `themeSwitcherDarkButton`, `themeSwitcherSystemButton`, `userMenuLogoutButton` |
| Table | `tablesSearchField`, `tablesFiltersTriggerButton` |
| Actions on records | `createAction`, `viewAction`, `editAction`, `deleteAction`, `restoreAction`, `forceDeleteAction` |
| Actions on related records | `attachAction`, `detachAction`, `associateAction`, `dissociateAction` |
| Files | `exportAction`, `importAction` |

If a place isn't in `panel.icons`, use your own icon for it.

### What a drawing holds

A drawing is a list of SVG elements on a grid of 24 by 24. Each one has a tag and its attributes. This is a circle:

```json
[["circle", { "cx": "12", "cy": "12", "r": "8" }]]
```

It follows the style of Lucide unless its attributes say otherwise: no fill, a line two units wide in the color of the text, and round ends and corners.

These are the only tags and attributes that a drawing may have:

| Part | Allowed |
|---|---|
| Tags | `circle`, `ellipse`, `line`, `path`, `polygon`, `polyline`, `rect` |
| Shape | `cx`, `cy`, `d`, `height`, `pathLength`, `points`, `r`, `rx`, `ry`, `transform`, `width`, `x`, `x1`, `x2`, `y`, `y1`, `y2` |
| Fill | `fill`, `fill-opacity`, `fill-rule`, `clip-rule`, `opacity` |
| Line | `stroke`, `stroke-width`, `stroke-opacity`, `stroke-linecap`, `stroke-linejoin`, `stroke-miterlimit`, `stroke-dasharray`, `stroke-dashoffset` |

Every value is text. Refuse anything else, such as a script, a link, an event handler or a style.
