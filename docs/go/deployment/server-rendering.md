---
title: Render pages on the server
description: Give a page's first document its rows and fields, from a Node process that runs beside the binary.
type: how-to
related:
  - deployment/deployment
  - panels/branding
  - deployment/doctor
prerequisites:
  - concepts/schema-and-renderers
---

By default a panel's first document holds its painted shell, and the browser draws the page once it has the renderer's bundle. `Panel.SSR` puts the page in that document: the rows of a list, the fields of a form, the figures of a dashboard. It takes a Node process on each host, so it's off until you ask for it, and a panel without it needs only its binary.

## Decide whether you need it

The server renders a full page load alone, such as a bookmark, a link in an email, a new tab or a reload. Inside the panel, each visit fetches JSON as before. It's worth its process when people reach the panel through links all day, from phones or over slow connections.

The browser suite opens The Forge both ways and counts the round trips, one after another, until the content shows. These are the limits it holds the pages to:

| Page | Drawn by the browser | Rendered on the server |
|---|---|---|
| Dashboard, first visit | 3 | 2 |
| List of posts, first visit | 3 | 2 |
| Form of a post, first visit | 4 | 2 |
| Any of them, with the files in the browser's cache | 1 | 1 |

With the files in the cache, the server saves the time that the browser spends running the bundle, and no round trip. The first usable input comes no sooner either way: a rendered page accepts typing and clicks once the browser has loaded the bundle and taken the page over.

Halogen's [browser trace](https://github.com/halogenhq/halogen/blob/main/conformance/browser/trace.spec.ts) measures both moments in milliseconds on the Go Forge, with the server and without it, on a processor slowed four times.

### What it costs

| Cost | What to expect |
|---|---|
| A Node process on each host | Node 26 or later. One process renders for every panel of the application, and for its own Inertia pages. |
| Its memory | Node, the renderer's code and each locale's messages. Measure it with your pages, and set a limit at which the supervisor restarts it. |
| Its processor | One thread renders one page at a time, so pages that arrive together queue. |
| A step in each deploy | Run `halogen:ssr` for the process's files, and start the process again with the release. |
| A larger document | The markup comes beside the page's data, before compression. |

## Turn it on

Call `SSR` on the panel:

::include[../../../go/examples/shop/docs/deployment/server-rendering/admin/panel.go#deployment/server-rendering/panel]{meta='title="admin/panel.go"'}

The renderer's bundle needs an `ssr.js`, as that of `halogenhq.dev/halogen/react` has. Without one, `laravel.New` returns this error:

```text
halogen: the admin panel: the renderer react's bundle has no ssr.js, which SSR renders the pages with: update the renderer, or drop SSR
```

The framework has a switch of its own, for every Inertia page of the application:

```ini {title=".env"}
INERTIA_SSR=true
```

It sends the server the pages of the panels that call `SSR`, and no other panel's. The application's own pages go there too, so [answer for them](#share-the-process-with-your-own-pages) if it has any.

## Run it with each release

Write the files that Node runs on each deploy, once your own frontend is built:

```shell
./shop halogen:ssr
```

They go to `bootstrap/ssr` in the application's directory:

| File | What it holds |
|---|---|
| `halogen.js` | The `ssr.js` of the panels' renderer. It needs no `node_modules`. |
| `halogen.json` | Each locale's messages, and the asset version of each panel that calls `SSR` |
| `app.js` | The server, unless the application has [one of its own](#share-the-process-with-your-own-pages) |

Then keep the process under the supervisor that keeps the application:

```shell
node bootstrap/ssr/app.js
```

It listens on `127.0.0.1:13714`, which is where Laravel Go looks for it, and answers `GET /health` once it's ready. `INERTIA_SSR_URL` names another address, for a process in a container of its own. Its `app.js` then listens beyond the loopback interface:

```js {title="bootstrap/ssr/app.js"}
import { serve } from './halogen.js';

await serve({ host: '0.0.0.0' });
```

Each time you run the command, start the process again. The panel's asset version changes with the theme, an asset module or a catalog, and a process from before the change renders none of the panel's pages.

:::warning
The process has no authentication: it renders what it's sent, and `/shutdown` stops it. Keep its port on the host or on a private network. What it receives is the page's props, as the signed-in user sees them.
:::

## Share the process with your own pages

Laravel has one address for every Inertia page, so one process renders your own pages and the panels'. `halogen:ssr` keeps an `app.js` that it didn't write. Pass the panel's pages from your entry to the `halogen.js` beside its build:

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

Name the SSR build's output `app.js` with Vite's `output.entryFileNames`, and run `halogen:ssr` after the build, which may empty the directory. All the panels in one process use one renderer.

## What the browser still draws

Some of a panel comes as it does without `SSR`:

- The login and the other account pages, the error page and your [custom pages](../../panels/pages.md#custom-pages), each after its shell.
- Components of your own or of a plugin, whether from an asset module or a custom element, with the rich, Markdown and code editors. A placeholder keeps their room.
- The drawing of a chart, on the canvas that the server's page holds beside the chart's legend and its table of values. Chart.js draws it.
- Whatever loads after the page in any case, such as a deferred widget's data.

The browser keeps some state for its user, and applies it as it takes the page over: folded navigation groups, the last tab, a paused poll, the query of a list and a draft. On a phone, a list's table becomes cards at that moment.

Before it, the navigation's links already work. The content is [inert](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Global_attributes/inert), so that a form can't lose what someone types into it.

## When a page isn't rendered

The user gets the painted shell, and the browser draws the page. Nothing on the page says that the server failed to.

| Cause | Where it shows |
|---|---|
| The process is down, or takes longer than five seconds | An error that the application reports for each page |
| The panel changed after `halogen:ssr` ran | A line in the process's log, and a finding of the [doctor](doctor.md) while `INERTIA_SSR` is on |
| The page throws while it renders | A line in the process's log that names the component and the place. It leaves the message out, which can quote the page's data. |
| Vite's development server is running | Inertia asks it for the pages, and it has none of the panel's |

## See also

- How-to: [Deploy a panel](deployment.md)
- Reference: [Console commands](../../reference/commands.md)
- Explanation: [Where a panel spends its time](../concepts/performance.md)
- Reference: [The renderer's bundle](../../shared/renderer-contract.md)
