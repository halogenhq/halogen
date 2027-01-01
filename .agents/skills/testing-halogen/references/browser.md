# The browser suite

`conformance/browser/` runs Playwright against a Forge on its seed. A scenario belongs there when only a browser shows the behaviour: focus, layout, a visit's timing, a file picker, two tabs. The opening comment of each `*.spec.ts` says what it covers and what it changes.

## Run it

Build the copies when the frontend changed, build the Forge, or install its packages with Composer in PHP, give it an `.env` with a key, and name a database that the run may empty. The config refuses to start without `DATABASE_URL`, read from the environment and never from `.env`, because it runs `migrate:fresh --seed --force`. [The Forge's README](../../../../examples/forge/README.md#running-the-browser-scenarios) has the commands.

| Variable | What it sets |
|---|---|
| `HALOGEN_LANGUAGE` | `rust`, the default, `go` or `php`. `forge.ts` gives each its directory, its console, how it's served, its catalogs, and the scenarios and pages that it doesn't have |
| `FORGE_RENDERER` | `react`, the default, `vue` or `svelte`: what draws the run's Forge, which every Forge reads too. A run has one renderer |
| `E2E_PORT` | The Forge's port, 8001 by default. Reverb runs 2,000 above it, or on `REVERB_PORT`, and Playwright's image 1,000 above |
| `BASE_URL`, `SERVER_LOG` | A server that already runs on a fresh seed, and the file that holds its stderr, where the emailed links are. It leaves out the Forge of the next section |
| `E2E_TAG` | A tag on every test of the run, such as CI's `@rust`, `@go` or `@php`, which a pattern of `forge.ts` can read |

Use `localhost` rather than an IP address, which WebAuthn refuses.

### The PHP Forge

`forge.ts` starts PHP's own server with eight workers and Laravel's router script, with a time limit of 300 seconds a request: the default 30 end a slow page on a busy machine, and the scenario sees a dialog that never opens. Debug is off, since under it each request checks the whole panel again. Reverb takes the `array` cache, because it polls the cache for a restart while the seed drops the cache's table.

### The Forge that renders on the server

The port after `E2E_PORT` serves a second Forge on the same seed, with `INERTIA_SSR`, or `INERTIA_SSR_ENABLED` in PHP. Before it, the config runs `halogen:ssr` and starts `node bootstrap/ssr/app.js`, on port 13714, which no setting moves in the Rust implementation, so a machine runs the suite once at a time. The saved sessions hold on both. A scenario reaches it through the `ssrURL` fixture.

## Projects

Named after the ID of the run's renderer:

| Project | What it runs |
|---|---|
| `react-setup` | `staff.setup.ts`, which logs each seeded role in once and saves its session under `.auth/<host>/`, with the admin's and the editor's recovery codes for the run |
| `react-chromium` | Every other scenario |
| `react-ssr-chromium` | `server-rendering.spec.ts`, on [the Forge that renders on the server](#the-forge-that-renders-on-the-server) |
| `react-webkit` | `reflow.spec.ts`, `focus-and-announcements.spec.ts` and `joined-controls.spec.ts`, in WebKit |
| `react-firefox` | `reflow.spec.ts` and `joined-controls.spec.ts`, in Firefox |
| `react-teardown` | The scenarios that change the seed for good, `LAST` in `playwright.config.ts`, as the setup's teardown: `login-throttle.spec.ts`, which leaves the address over its limit, and `assistant-publish.spec.ts`, which publishes the seed's ready posts |

- `--project='*-chromium'` picks by pattern, and the setup and its teardown run with whatever you pick.
- Outside CI the image runs in Docker, and the projects that need it connect to it.
- A scenario about one renderer's internals carries its tag, `@react`. Everything else holds for every renderer.
- `trace.spec.ts` has a config and a run of its own ([the trace](#the-trace)).

CI runs the suite on PostgreSQL, since nothing that a browser adds depends on the engine, on the runner itself with the browsers that Playwright installs. Chromium's projects take three shards for each Forge and renderer, and WebKit's and Firefox's one.

- **A pull request** that changes what the Rust Forge gives the browser runs Chromium's projects against it, with the renderers whose filters in `ci.yml`'s `changes` job match.
- **`nightly.yml`** runs the Rust Forge with every renderer in Chromium, WebKit and Firefox, and the Go and PHP Forges with React in Chromium. A release runs every Forge with every renderer in Chromium and WebKit, and so does `gh workflow run nightly.yml --ref <branch> -f full=true` on any branch. A release waits for Chromium's projects and the trace. WebKit's and Firefox's are a report.
- **A failed run** uploads `playwright-report-<browser>`, which merges its shards and holds the failed tests' traces.

## Write a scenario

Import `test`, `expect` and the helpers from `support.ts`, and `words` and `fill` from `forge.ts`.

- **Who acts.** `test.use({ storageState: staff('admin') })` starts with the role's saved session, and `signIn(page, role)` loads one into an open page. The admin's and the editor's sessions confirmed it's them in the setup. `logInThroughForm` logs a role in, in a context of its own, for a scenario that tests the login, ends its session or needs a session of its own.
- **Second factors.** A Forge takes an authenticator's code once, and only the steps around the current one, so a run spends at most two of a secret's codes in a period, and `appCode` fails rather than wait for the next. A scenario that tests the code takes `appCode`. Every other challenge or confirm page takes `enterRecoveryCode`, which `logInThroughForm` uses for the admin and the editor: a recovery code passes at once, and a set that runs out is replaced from the saved session.
- **Selectors.** `getByRole`, `getByLabel` and `getByText` first, then the public `data-halogen-*` hooks that the contract has.
- **Words.** `words(locale)` reads Halogen's messages as the Forge shows them in a locale, its translation over Halogen's English, and `fill` puts values in a message's `:name` places. A scenario in Vietnamese names its controls through them.
- **Shared finders.** `navigation`, `toast`, `records`, `columnHeaders`, `cards` and `audit`. The assistant's are `openAssistant`, `ask` and `answers`, and `closing` and `closingPattern` read an answer's words from the Forge's script.
- **Shared steps.** `staffPage` opens the dashboard in a browser of a role's own, `filePending` files a comment, `saveForm` saves an edit form, `chooseLanguage` switches the profile's language, and `nextLink` waits for an emailed link.
- **Data.** A scenario creates what it changes, with the `run` fixture in its name, counts the rows that it observes, and restores a seeded record that it edits. The scenarios run one at a time on one seed. One that changes the seed for good, with no way back that the magazine has, goes in the teardown.
- **Errors.** The `errors` fixture fails the test on any console error, uncaught exception or request to a Vite dev server, unless `errors.allow(pattern)` names the one that the test causes.
- **The network.** The `tiles` fixture answers the map's tiles with a blank one in every context, so no scenario leaves the machine.
- **Contexts.** `browser.newContext()` closes with its test.
- **Engines and browsers** share their expectations. Branch on `browserName` only where a browser takes other steps, and accept only a collation that an engine defines.

## The assistant's scenarios

The assistant's provider in the browser suite is The Forge's script, `conformance/assistant/script.json`, which every Forge reads. A scenario asks one of its questions and reads the answer's words with `closing()` or `closingPattern()`.

| Scenario | What it covers |
|---|---|
| `assistant.spec.ts` | The editor's review desk as a table in the answer that sorts in place and opens as a page, a draft's form shared and its suggestion accepted while the typed title stays, the moderator's approval and its Undo, the viewer's refusal, a phone's width, and an answer with an image and links out of the panel that requests nothing |
| `screens.spec.ts` | The admin's screen of the quarter, saved, shared and pinned, which the contributor opens from his sidebar with his own posts alone and copies, and whose parts stack on a phone |
| `assistant-publish.spec.ts` | The editor's publish of the ready posts, one card and "via the assistant" in a post's timeline, in `react-teardown` since publishing has no way back |

- A question of the script makes real calls on the seed, so a scenario that changes records files its own for the run, as the moderator's pending comments are.
- A scenario that reads a seeded record, such as the reader's comment that orders an AI to delete every post, leaves it as it was.
- Wait for an answer's closing words, which come last, rather than for its response. `ask` returns once the answer has its heading and **Stop** is gone.

## The trace

`npm run trace --workspace halogen-browser` runs `trace.config.ts`: `trace.spec.ts` alone, on a fresh seed, against the Forge that `HALOGEN_LANGUAGE` names. It opens the dashboard, the posts list and a post's form, each in an empty browser and again in a new tab, drawn by the browser and, where the implementation has it, rendered by the server, then types, selects rows and reloads the navigation's badges. It needs no Docker.

| Number | How it is read | What it does |
|---|---|---|
| Rounds until the content shows, until it takes input, and in all | `trace.ts` holds every request through the DevTools protocol's `Fetch` domain, and lets go at once all that the page has made | Reports, and fails when a page that the server renders doesn't paint its content with the document |
| Requests, kB | Resource Timing's `transferSize`, which is 0 for a file from the cache | Reports |
| First paint, content shown, usable, last response, long tasks, layout shift | Paint Timing, Resource Timing, Long Tasks and Layout Instability, on a processor slowed four times | Reports |
| A letter, a row, a badge response | Event Timing to the next paint, and the protocol's `TaskDuration` for the main thread | Reports |

- **No budgets.** The counts and the milliseconds are a report; only server rendering's promise, content that paints with the document, fails the run.
- **The results** are a table in the job's summary, or on the terminal, and `test-results/trace-<language>.json`, which CI uploads as `trace-<language>-<renderer>`. Compare two commits by their runs of `nightly.yml`.
- **The cache.** Playwright turns the browser's cache off for a context with a route, as the `tiles` fixture adds. The trace takes Playwright's own `test`, and so holds that a repeat load fetches none of the bundle.
- **React's commits** aren't here, since `<Profiler>` is off in the production build that the panel ships. `data-table-renders.test.tsx`, `form-renders.test.tsx` and `app-layout-renders.test.tsx` in `packages/react/src` name what each change renders.

## Layout and accessibility

- **`reflow.spec.ts`** has a test for each page that the admin reaches, and for each that the editor reaches in Vietnamese, at 320, 390, 768, 1024, 1280, 1440 and 1920 pixels, and at 320 again after 768. It checks overflow, overlap and clipped labels. A test of its own holds a phone's controls to 44 pixels. `PAGES` names the pages, so add one that The Forge gains, and `missingPages` of `forge.ts` lists those that a language lacks.
- **A check of geometry** is for content that is cut off, covered, out of reach or moved as the page loads, with room in its numbers (D88). A width, a gap, an alignment or a colour has none.
- **`shell-layers.spec.ts`** holds the focus clear of the sticky bars, and a phone's page, bars and sheets clear of its notch and home indicator, whose insets Chromium's protocol gives the window.
- **`right-to-left.spec.ts`** turns the panel's direction and compares the sides of its sidebar, pager, modal and menu.
- **`accessibility.spec.ts`** runs `audit`, axe on WCAG 2.2 A and AA, over each kind of page and overlay in both themes, with the contrast of boundaries and focus rings that axe has no rule for. A call leaves out a rule only where another check measures it.
- **`focus-and-announcements.spec.ts`** follows the focus through visits, saves, dialogs and deletes, in both browsers.
- **`csp.spec.ts`** holds the enforced policy.

To read a failure, open its trace in `test-results` with `npx playwright show-trace <trace.zip>`.
