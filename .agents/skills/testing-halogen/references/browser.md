# The browser suite

`conformance/browser/` runs Playwright against a Forge on its seed. A scenario belongs there when only a browser shows the behaviour: focus, layout, a visit's timing, a file picker, two tabs. The opening comment of each `*.spec.ts` says what it covers and what it changes.

## Run it

Build the copies when the frontend changed, build the Forge, give it an `.env` with a key, and name a database that the run may empty. The config refuses to start without `DATABASE_URL`, read from the environment and never from `.env`, because it runs `migrate:fresh --seed --force`. [The Forge's README](../../../../rust/examples/demo/README.md#running-the-browser-scenarios) has the commands.

| Variable | What it sets |
|---|---|
| `HALOGEN_BACKEND` | `rust`, the default, or `go`. `backend.ts` gives each its directory, its console, its catalogs and the scenarios that it doesn't serve yet |
| `E2E_PORT` | The Forge's port, 8001 by default. Reverb runs 2,000 above it, or on `REVERB_PORT`, and Playwright's image 1,000 above |
| `BASE_URL`, `SERVER_LOG` | A server that already runs on a fresh seed, and the file that holds its stderr, where the emailed links are. It leaves out the Forge of the next section |
| `E2E_TAG` | A tag on every test of the run, such as CI's `@rust` or `@go`, which a pattern of `backend.ts` can read |

Use `localhost` rather than an IP address, which WebAuthn refuses.

### The Forge that renders on the server

The port after `E2E_PORT` serves a second Forge on the same seed, with `INERTIA_SSR`. Before it, the config runs `halogen:ssr` and starts `node bootstrap/ssr/app.js`, on port 13714, which no setting moves in the Rust implementation, so a machine runs the suite once at a time. The saved sessions hold on both. A scenario reaches it through the `ssrURL` fixture.

## Projects

Each renderer has its own, named after its ID:

| Project | What it runs |
|---|---|
| `react-setup` | `staff.setup.ts`, which logs each seeded role in once and saves its session under `.auth/<host>/`, with the admin's and the editor's recovery codes for the run |
| `react-visual-chromium`, `react-visual-webkit` | `visual.spec.ts` on the untouched seed, in Playwright's Linux image |
| `react-chromium` | Every other scenario |
| `react-ssr-chromium` | `server-rendering.spec.ts`, on [the Forge that renders on the server](#the-forge-that-renders-on-the-server) |
| `react-webkit` | `reflow.spec.ts`, `focus-and-announcements.spec.ts` and `joined-controls.spec.ts`, in the image |
| `react-teardown` | The scenarios that change the seed for good, `LAST` in `playwright.config.ts`, as the setup's teardown: `login-throttle.spec.ts`, which leaves the address over its limit, and `assistant-publish.spec.ts`, which publishes the seed's ready posts |

- `--project='*-chromium'` picks by pattern, and the setup and its teardown run with whatever you pick.
- Outside CI the image runs in Docker, and the projects that need it connect to it.
- A scenario about one renderer's internals carries its tag, `@react`. Everything else holds for every renderer.
- `trace.spec.ts` has a config and a run of its own ([the trace](#the-trace)).

CI runs both Forges on PostgreSQL, since nothing that a browser adds depends on the engine, in four shards each. The `e2e` label runs Chromium's projects, WebKit's screenshots and the trace, and `full.yml` adds WebKit's other projects. WebKit's screenshots are of the Rust Forge alone. A failed shard uploads its traces, and `playwright-report` merges every shard.

## Write a scenario

Import `test`, `expect` and the helpers from `support.ts`, and `words` and `fill` from `backend.ts`.

- **Who acts.** `test.use({ storageState: staff('admin') })` starts with the role's saved session, and `signIn(page, role)` loads one into an open page. The admin's and the editor's sessions confirmed it's them in the setup. `logInThroughForm` logs a role in, in a context of its own, for a scenario that tests the login, ends its session or needs a session of its own.
- **Second factors.** A Forge takes an authenticator's code once, and only the steps around the current one, so a run spends at most two of a secret's codes in a period, and `appCode` fails rather than wait for the next. A scenario that tests the code takes `appCode`. Every other challenge or confirm page takes `enterRecoveryCode`, which `logInThroughForm` uses for the admin and the editor: a recovery code passes at once, and a set that runs out is replaced from the saved session.
- **Selectors.** `getByRole`, `getByLabel` and `getByText` first. The lint `playwright/no-raw-locators` allows only the public `data-halogen-*` hooks, and its list grows only with a hook that the contract has.
- **Words.** `words(locale)` reads Halogen's messages as the Forge shows them in a locale, its translation over Halogen's English, and `fill` puts values in a message's `:name` places. A scenario in Vietnamese names its controls through them.
- **Shared finders.** `navigation`, `toast`, `records`, `columnHeaders`, `cards` and `audit`. The assistant's are `openAssistant`, `ask` and `answers`, and `closing` and `closingPattern` read an answer's words from the Forge's script.
- **Data.** A scenario creates what it changes, with the `run` fixture in its name, counts the rows that it observes, and restores a seeded record that it edits. The scenarios run one at a time on one seed. One that changes the seed for good, with no way back that the magazine has, goes in the teardown.
- **Errors.** The `errors` fixture fails the test on any console error, uncaught exception or request to a Vite dev server, unless `errors.allow(pattern)` names the one that the test causes.
- **The network.** The `tiles` fixture answers the map's tiles with a blank one in every context, so no scenario leaves the machine.
- **Contexts.** `browser.newContext()` closes with its test.
- **Engines and browsers** share their expectations. Branch on `browserName` only where a browser takes other steps, and accept only a collation that an engine defines.

## The assistant's scenarios

The assistant's provider in the browser suite is The Forge's script, `conformance/assistant/script.json`, which both Forges read. A scenario asks one of its questions and reads the answer's words with `closing()` or `closingPattern()`.

| Scenario | What it covers |
|---|---|
| `assistant.spec.ts` | The editor's review desk as a table in the answer that sorts in place and opens as a page, a draft's form shared and its suggestion accepted while the typed title stays, the moderator's approval and its Undo, the viewer's refusal, a phone's width, and an answer with an image and links out of the panel that requests nothing |
| `screens.spec.ts` | The admin's screen of the quarter, saved, shared and pinned, which the contributor opens from his sidebar with his own posts alone and copies, and whose parts stack on a phone |
| `assistant-publish.spec.ts` | The editor's publish of the ready posts, one card and "via the assistant" in a post's timeline, in `react-teardown` since publishing has no way back |

- A question of the script makes real calls on the seed, so a scenario that changes records files its own for the run, as the moderator's pending comments are.
- A scenario that reads a seeded record, such as the reader's comment that orders an AI to delete every post, leaves it as it was.
- Wait for an answer's closing words, which come last, rather than for its response. `ask` returns once the answer has its heading and **Stop** is gone.

## The trace

`npm run trace --workspace halogen-browser` runs `trace.config.ts`: `trace.spec.ts` alone, on a fresh seed, against the Forge that `HALOGEN_BACKEND` names. It opens the dashboard, the posts list and a post's form, each in an empty browser and again in a new tab, drawn by the browser and rendered by the server, then types, selects rows and reloads the navigation's badges. It needs no Docker.

| Number | How it is read | What it does |
|---|---|---|
| Rounds until the content shows, until it takes input, and in all | `trace.ts` holds every request through the DevTools protocol's `Fetch` domain, and lets go at once all that the page has made | Fails over its budget |
| Requests, kB | Resource Timing's `transferSize`, which is 0 for a file from the cache | Fails over its budget |
| First paint, content shown, usable, last response, long tasks, layout shift | Paint Timing, Resource Timing, Long Tasks and Layout Instability, on a processor slowed four times | Reports |
| A letter, a row, a badge response | Event Timing to the next paint, and the protocol's `TaskDuration` for the main thread | Reports |

- **The budgets** are in `trace-budgets.ts`, by page and load. A page that the server renders has one, for the rounds until its content shows, and reports the rest. Work that lowers a count lowers its budget in the same change. Milliseconds have none, since they follow the machine.
- **The results** are a table in the job's summary, or on the terminal, and `test-results/trace-<backend>.json`, which CI uploads as `trace-rust` and `trace-go`. Compare two commits by their runs with the `e2e` label.
- **The cache.** Playwright turns the browser's cache off for a context with a route, as the `tiles` fixture adds. The trace takes Playwright's own `test`, and so holds that a repeat load fetches none of the bundle.
- **React's commits** aren't here, since `<Profiler>` is off in the production build that the panel ships. `data-table-renders.test.tsx`, `form-renders.test.tsx` and `app-layout-renders.test.tsx` in `packages/react/src` name what each change renders.
- **The JavaScript of each page** has its budget in `packages/react/.size-limit.js` (`halogen-frontend`).

## Screenshots

`visual.spec.ts` shoots each kind of page and overlay at 390 pixels with touch and 1440 with a mouse. Chromium covers both themes and the compact density at 1440, WebKit the light theme.

- **Baselines** are in `__screenshots__/react/` and `__screenshots__/react-webkit/`, shared by both backends.
- **They come from CI alone.** Look at the expected, the actual and the diff first. When the change is meant, add the `update snapshots` label, and Halogen Bot commits the baselines to the branch. Review each image: the run on the bot's commit compares every baseline it took, WebKit's too, and fails on one that it took wrong. A refactor changes none.
- **What follows the calendar or the clock** is hidden with its geometry kept. `dated()` masks each `<time>`, the audience chart and the month's writer fees. `visual.css` gives a `<time>` one width, and hides a chart's date labels through `data-halogen-chart-labels`, a date field's text, a list's date groups, a compared stat and the posts' weekly chart.
- `settle` waits for the deferred props, the parts that load on scroll and the parts whose code is on its way, each of which shows a busy placeholder of its size, before a shot.

## Layout and accessibility

- **`reflow.spec.ts`** walks every page that the admin reaches, and the editor in Vietnamese, at 390, 768, 1024, 1280, 1440 and 1920 pixels. It checks overflow, overlap, clipped labels and the targets: 24 pixels for a mouse, 44 for a finger.
- **`accessibility.spec.ts`** runs `audit`, axe on WCAG 2.2 A and AA, over each kind of page and overlay in both themes, with the contrast of boundaries and focus rings that axe has no rule for. A call leaves out a rule only where another check measures it.
- **`focus-and-announcements.spec.ts`** follows the focus through visits, saves, dialogs and deletes, in both browsers.
- **`csp.spec.ts`** holds the enforced policy, which the visuals bypass for their stylesheet.

To read a failure, open the images in `test-results`, or the trace with `npx playwright show-trace <trace.zip>`.
