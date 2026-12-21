---
title: Render pages on the server
description: Send a page's rows and fields in its first document, with a Node process beside the application.
type: how-to
related:
  - deployment/deployment
  - deployment/performance
  - panels/branding
prerequisites:
  - concepts/schema-and-renderers
---

A panel paints its shell first and draws the page once the renderer's bundle has loaded. With `Panel::ssr`, the first document holds the page itself, its rows, fields and figures. In exchange, each host runs a Node process. It's off by default, and a panel without it needs no Node.

## Decide whether you need it

Only a full page load is rendered on the server: a bookmark, a link in an email, a new tab or a reload. A visit within the panel fetches JSON either way. Turn it on when people open the panel through links all day, on phones or over slow connections.

The Forge's browser suite holds its pages to these round trips, one after another, until the content shows:

| Page | Drawn by the browser | Rendered on the server |
|---|---|---|
| Dashboard, first visit | 3 | 2 |
| List of posts, first visit | 3 | 2 |
| Form of a post, first visit | 4 | 2 |
| Any of them, with the files in the browser's cache | 1 | 1 |

On a repeat visit the server saves no round trip, only the time that the browser spends running the bundle before it draws. The first usable input gains nothing in either case. The page accepts typing and clicks once the bundle has loaded and taken it over, which is when a page that the browser draws accepts them.

Halogen's [browser trace](https://github.com/halogenhq/halogen/blob/main/conformance/browser/trace.spec.ts) reports both moments in milliseconds, with and without the server, on a processor slowed four times.

### What it costs

| Cost | What to expect |
|---|---|
| A Node process on each host | Node 26 or later, beside the application. One process serves every panel of the application, and its own Inertia pages. |
| Its memory | Node, the renderer's code and the messages of each locale. Measure it under your own pages, and give its supervisor a limit to restart it at. |
| Its processor | A page renders on one thread, so the pages that arrive together wait for each other. |
| A step in each deploy | `halogen:ssr` writes the process's files, and the process starts again with the release. |
| A larger document | It holds the markup beside the page's data, before compression. |

## Turn it on

Add `ssr()` to the panel:

::include[../../../rust/examples/shop/docs/deployment/src/server_rendering.rs#deployment/server-rendering/panel]{meta='title="src/admin/mod.rs"'}

The panel fails to boot when its renderer's bundle has no `ssr.js`. `halogen-react` has one.

Then set Laravel's own switch, which every Inertia page of the application shares:

```ini {title=".env"}
INERTIA_SSR=true
```

An application that already renders its own pages this way keeps doing so, and a panel without `ssr()` stays out of it.

## Run it with each release

On each deploy, after your own frontend builds and before the application starts, write the files that Node runs:

```shell
./halogen-shop halogen:ssr
```

The command fills `bootstrap/ssr` in the application's directory:

| File | What it holds |
|---|---|
| `halogen.js` | The renderer's `ssr.js`, which needs no `node_modules` |
| `halogen.json` | The messages of each locale and the asset version of each panel with `ssr()` |
| `app.js` | The server, unless the application has [its own](#share-the-process-with-your-own-pages) |

Keep the process running beside the application, under the same supervisor:

```shell
node bootstrap/ssr/app.js
```

It listens on `127.0.0.1:13714`, where Laravel Rust sends each page. `GET /health` answers once it's ready. Outside debug mode Laravel looks for `bootstrap/ssr/app.js` once, so start the application after the command.

Start the process again whenever you run the command. A build of the theme, of an asset module or of a catalog changes the panel's asset version, and a process from before it renders none of the panel's pages.

:::warning
The process renders whatever it's sent and stops at `/shutdown`, with no authentication. Keep its port off the network. Each request holds the props of a page as its user sees it.
:::

## Share the process with your own pages

Laravel sends every page to one address, so an application with Inertia pages of its own answers for both. `halogen:ssr` leaves an `app.js` that it didn't write alone. In your own entry, hand the panel's pages to the `halogen.js` beside its build:

```jsx {title="resources/js/ssr.jsx"}
import { createInertiaApp } from '@inertiajs/react';
import createServer from '@inertiajs/react/server';
import { renderToString } from 'react-dom/server';

// Vite's development server has none of the panel's pages, which then come with their shell.
const halogen = import.meta.env.PROD
    ? await import(/* @vite-ignore */ new URL('./halogen.js', import.meta.url).href)
    : { render: () => null };
const pages = import.meta.glob('./pages/**/*.jsx');

const renderApp = (page) =>
    createInertiaApp({
        page,
        render: renderToString,
        resolve: (name) => pages[`./pages/${name}.jsx`](),
        setup: ({ App, props }) => <App {...props} />,
    });

createServer((page) => (page.component.startsWith('Halogen/') ? halogen.render(page) : renderApp(page)), {
    host: '127.0.0.1',
});
```

Have the SSR build write it as `bootstrap/ssr/app.js`, the name that Laravel looks for, with Vite's `output.entryFileNames`. Run `halogen:ssr` after the build, which may empty the directory. Panels that share the process need the same renderer.

## What the browser still draws

These arrive as they do without `ssr()`:

- The login and the other account pages, the OAuth consent, the error page and your [custom pages](../../panels/pages.md#custom-pages), each after its shell.
- Your components and a plugin's, custom elements and asset modules included, and the rich, Markdown and code editors. Their placeholders hold the space.
- A chart's drawing. The server's page holds the chart's canvas, its legend and its table of values, and Chart.js draws on the canvas.
- What loads after the page anyway, such as a deferred widget's data.

What the browser remembers applies once it has taken the page over: folded navigation groups, the last tab, a paused poll, a list's remembered query and a restored draft. A phone gets a list as its table, which turns into cards at the same moment.

Until then the navigation's links work, and the content is [inert](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Global_attributes/inert), so nothing that someone types is lost.

## When a page isn't rendered

The panel sends its shell and the browser draws the page, as without `ssr()`. The user sees no error.

| Cause | Where it shows |
|---|---|
| The process isn't running, or answers later than five seconds | A warning in the application's log |
| The panel changed after `halogen:ssr` ran | A line in the process's log, and a finding of the [doctor](doctor.md) while `INERTIA_SSR` is on |
| The page throws while it renders | A line in the process's log, with the component and the place. The message stays out, since it can quote the page's data. |
| Vite's development server is running | Inertia sends pages to it, and it has none of the panel's |

## See also

- How-to: [Deploy a panel](deployment.md)
- Reference: [Console commands](../../reference/commands.md)
- Explanation: [Where a panel spends its time](../concepts/performance.md)
- Reference: [The renderer's bundle](../../shared/renderer-contract.md)
