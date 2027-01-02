# Requests, sessions and realtime

This names React's files. Vue and Svelte have them at the same path, as [the renderers](../SKILL.md#the-renderers) says.

The server saves the session for a write, a whole page and a visit that the user starts on the page, such as a filter's. The page's own reads go out side by side, take no toast and don't extend the session: polls, deferred props, live updates, JSON, uploads, channel authorizations.

`visitOptions` decides it for every visit, as Inertia's global visit options. A synchronous visit with `only`, `except` or `reset` is the user's and carries `X-Halogen-Save-Session`. So a reload that runs by itself is async, as `router.reload` is, and a visit that the user picks is not. A whole page goes without the header, since Inertia matches a click with its prefetch by their headers. Every visit carries `X-Halogen-Tab`, the tab's name, by which the server gives a write's answer to the tab that asked.

Three things still need an order, which `writes.ts` keeps for the router's visits:

- **Writes go one at a time**, after the write or the visit to another page in flight. Inertia interrupts a visit when the next one starts, and the `cookie` session driver has no lock on the server.
- **A reload of the page's props** never lands after a write that the server hadn't run when it read them.
- **A form** runs its live change, validation, action and save in the order that `form-session.ts` gives.

| Function | Use |
|---|---|
| `trackVisits` | Once, before the app: counts the visits |
| `visitOptions` | In `createInertiaApp`'s `defaults`: sends `X-Halogen-Save-Session` with the visits that save the session, and `X-Halogen-Tab` with each |
| `isWriting`, `isVisiting`, `subscribeToVisits` | What is in flight |
| `afterVisits` | Before a write. It gives one turn at a time. |
| `afterWrites` | Before a reload of the page's props |
| `yieldToWrites(options)` | A reload that its caller asks for again, which a write cancels |
| `isOutdated` | Whether the page that draws comes from the history, from before a write of this tab |
| `noteWrite` | After a write that no visit makes, such as the assistant's |
| `requestJson(config)` | A JSON request, with `errorMessage`, `fieldErrors`, `isUnauthenticated` and `isConfirmationRequired` to read its failure |
| `visitConfirmation(url, data)` | A JSON write that the server refused until the user confirms who they are: asks for it again as a visit, which leads to the confirm page. A form with changes asks before it leaves |
| `confirmFirst(action, run, { onWaiting, signal })`, of `./password-confirmation` | Before the run of an action that requires a confirmation. It asks the server, opens the renderer's dialog if the user has to answer, and runs once. Leaving the page or aborting `signal`, which a modal does as it closes, ends the question with its requests, and a late answer does nothing. `postRun` and the form session call it |
| `withRecordOrder` | An optimistic visit's records in their new order. Core patches the rows of a cell and of an action itself |
| `failed(page)` | Whether a visit that succeeded flashed a refusal |

`usePolling` is the one way to poll, in every renderer: it rests between two reloads, stops during a write and yields to one. `useIsWriting` and `useIsVisiting` read the counts.

- **Back and Forward** draw the page that the history kept, with no request. Once the tab has written, `writes.ts` then reloads what the page shows: the props that it has loaded, but the schemas, the values of lazy columns and a list or a timeline that scrolled past its first page. An edit page's record reloads through `createLiveRecord`, which merges it into the form and its draft. A visit of the user cancels the reload, and a redirect takes the page's place in the history.
- **A failed visit** keeps its page. `refusalToast` words what a page can't explain, such as a firewall's `403`, which has no JSON, and a `429` of the panel's shows the toast that it flashed. A proxy's answer, such as a 502 as the server restarts, and the empty 200 that Safari makes up fail their request like a lost connection (`gateway.ts`).
- **Optimistic writes** are Inertia's optimistic visits, in three places: an editable cell (`columns/cell-write.tsx`), an action without input (`postRun` in core's `action-run.ts`) and a reorder. Inertia rolls them back, and the cell shows its own error. An action patches the list's or the embedded table's rows. A page without rows has nothing to patch.
- **Precognition** has its own client, which `form-session.ts` drives.
- **The assistant's requests** are the panel's own, with its session and CSRF token, and none is an Inertia visit but a screen's page. A running answer holds no write's turn.

## An ended session

A write and a request that only reads the session get a `401` once the session has ended. It isn't an Inertia page, so Inertia hands it to the cancelable `httpException` event, which says nothing of the visit. `followSession` (`session-ended.ts`) takes it there, once, before the app:

- **A form that isn't saved keeps the page**, under one toast with a link to the login in another tab. The login sets the session's and the `XSRF-TOKEN` cookies, which each request reads as it goes, so the next save passes.
- **Any other page visits its own URL**, or the one that the user was opening, which the server sends to the login and back.
- **A `401` to that visit is a proxy's**, since the panel leads a visit to its login. The browser then loads the page, which the proxy leads to its own login. So it does at Cloudflare's challenge, whose answer has `cf-mitigated`. It loads once until a visit succeeds, which `sessionStorage` holds, and a second refusal shows the toast.
- **Which forms aren't saved** comes from `useUnsavedChanges`, the hook of the prompt before leaving, through `holdUnsavedForm`. A form that calls the hook needs nothing else.
- **A poll goes on** and shows no second toast. The first visit that succeeds dismisses it.
- **An `onHttpException` of a visit** runs before the event, and `false` from it stops the event. Let what `barrierOf` tells of through, as `keepPageOnRefusal` does.
- **A JSON request's `401`** never reaches the event. Where a refusal would show, call `endSession`, as the form session, `uploadFile`, `createActionModal` and the conversation do.

## A server that runs another version

A tab that is open over a deploy asks for chunks that are gone. `followVersion` (`panel-update.ts`) hears Vite's `vite:preloadError` and asks for the version with the smallest reload. Inertia answers a different version with its `location` event:

- **A visit of the user** goes on, and the browser loads the page in full, unless it would reload the page under a form that isn't saved.
- **A request that the page sends by itself**, such as a poll, stops there. One toast offers to reload, and `FailedNotice` offers the same in place of Try again.
- **A write's redirect** always goes on. `useUnsavedChanges` drops the browser's prompt when it leads to another page (`isLeavingForUpdate`). To the same page the prompt stays, since the answer doesn't say whether the save was refused.
- **A listener of `location`** has to look at `versionChange`, or it takes a poll for a download.

## Realtime

Inertia's live props run over the Pusher protocol, which Reverb speaks (D28, D33). Core's `createRealtime` holds the one connection, which `lib/realtime.ts` creates and the layout opens after the first paint, in a panel that broadcasts.

- **An event carries keys,** never a record, and the browser reloads the props under its user's policy.
- **A list** counts the changes and offers Refresh, so that no row moves under the user. One that refreshes by itself reloads.
- **An edit page** reloads the record alone and merges it field by field (`live-record.ts`), and the form's presence channel shares the field that a user is in, never its value (`record-presence.ts`). `use-live-record.ts` and `use-field-focus.ts` subscribe to them.
- **Polling waits for the socket.** The server sends every interval, and `useIsLive` tells whether the socket reloads a prop, so that its poll stops. `followSocket` in `realtime.ts` decides when the socket is lost and spreads the tabs over 15 seconds after a loss and a return. Never poll a live prop without it.
- The events' names are core's, checked against the contract's `BroadcastEvent`.
