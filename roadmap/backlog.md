# Backlog

Bugs and features that no release has yet. Take a bug before a feature, and the first row before the next. When a phase takes a row, move it into that phase's spec. Add a gap here with who meets it, how, and where The Forge would use it.

## Bugs

| Bug | Who meets it | Size | Phase |
|---|---|---|---|
| The sidebar's top fade stays once its list no longer scrolls | Someone who scrolls the open sidebar in Chrome and then closes groups until the list fits reads its first item greyed until the page reloads. Chromium keeps the registry's `scroll-fade-t` animation finished at its last frame once its scroller has nothing left to scroll. The documented way to know that something is scrolled above is [`@container scroll-state(scrollable: top)`](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Conditional_rules/Container_scroll-state_queries), which Chrome and Edge alone have, from 133. It styles what is inside the scroller, not the scroller, so the fade would be drawn by an element in it rather than by the scroller's mask | S | |
| In Svelte, a list may freeze when a tab is clicked while its table still loads | Someone who picks a tab within about a tenth of a second of the table's code arriving. The browser suite saw it once, on The Forge's posts in `dashboard-moderation.spec.ts`, and no later run repeats it. Svelte 5.63.1 fixes an effect that was unlinked twice ([#18815](https://github.com/sveltejs/svelte/pull/18815)), which may be the cause. If it comes back on that version, pause the page's debugger when the scenario times out and read the stack | S | |

## Features

| Feature | Why | Size | Phase |
|---|---|---|---|
| Sort by a related total with the framework's own filtered aggregate, in Rust | A list on SQLite sorts slowly by a sum, an average, a maximum or a minimum of a related resource with soft deletes, once it has thousands of records. Laravel Rust orders by a filtered count alone, and [rust#1536](https://github.com/laravel/rust-framework/issues/1536), which asked for the others, closed as not planned. If they come, Halogen's own subquery in `RelationFact::total` goes. The Forge would use it for what each writer was paid | S | |
| The HTTP API serves a record's private file to whoever may view the record | A script reads the path of an image or a file on a private disk, and has nowhere to download it. Until then the application adds a route of its own, which takes the record's key, asks the token and the policy and answers with the file, as the HTTP API page shows. `representation` can't sign a link, since it gets no context in Go and can't await in Rust | M | |
| Firefox in the night's report | A fault that shows in Firefox alone reaches its users, as the cut values of a select column did ([#1393](https://github.com/halogenhq/halogen/pull/1393)), since the support policy has Firefox tried by hand. Running `reflow.spec.ts` and `joined-controls.spec.ts` against The Forge, beside WebKit and outside the check that a release waits for, would find it. To decide: whether the night takes the time | S | |

## Refused

A PWA, chunked uploads, camera capture, a page builder, SQL Server, an HTML source button and replacing the layout's markup. Codemods, an LTS line, a metrics API and an eject command.
