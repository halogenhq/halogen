# Backlog

Bugs and features that no release has yet. Take a bug before a feature, and the first row before the next. When a phase takes a row, move it into that phase's spec. Add a gap here with who meets it, how, and where The Forge would use it.

## Bugs

| Bug | Who meets it | Size | Phase |
|---|---|---|---|
| The sidebar's top fade stays once its list no longer scrolls | Someone who scrolls the open sidebar in Chrome and then closes groups until the list fits reads its first item greyed until the page reloads. Chromium keeps the registry's `scroll-fade-t` animation finished at its last frame once its scroller has nothing left to scroll. The documented way to know that something is scrolled above is [`@container scroll-state(scrollable: top)`](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Conditional_rules/Container_scroll-state_queries), which Chrome and Edge alone have, from 133. It styles what is inside the scroller, not the scroller, so the fade would be drawn by an element in it rather than by the scroller's mask | S | |
| In Svelte, a list may freeze when a tab is clicked while its table still loads | Someone who picks a tab within about a tenth of a second of the table's code arriving. The browser suite saw it once, on The Forge's posts in `dashboard-moderation.spec.ts`, and no later run repeats it. Svelte 5.63.1 fixes an effect that was unlinked twice ([#18815](https://github.com/sveltejs/svelte/pull/18815)), which may be the cause. If it comes back on that version, pause the page's debugger when the scenario times out and read the stack | S | |
| An entry in a list's item repeats the id of an entry of its name outside it | Someone who listens to a form that shows an entry of one name both beside a repeater and in its items. Both have the id `<name>-label`, so each is read out with the first one's label. An item's fields take their ids from their path (`speakers.0.name`), and its entries should too, in the three renderers | S | |
| A preview of a field's Markdown or HTML beside the field | A form has one value a name. On create and edit it's the field's stored text, which a save sends back, so an entry of the same column shows that text without its formatting. The rendered text needs a value of its own on the wire | M | |
| A focused row opens its record in no other tab | Someone who works a list or a board by keyboard. The row takes the tab stop of its link and follows it on `Enter`, and `Cmd+Enter` or `Ctrl+Enter`, which open a focused link in a tab, do nothing there. In The Forge that is a moderator who keeps the queue open beside a comment. To decide: a resource's action may bind `mod+enter` on the focused row, so either it or the row's link comes first | S | |

## Features

| Feature | Why | Size | Phase |
|---|---|---|---|
| Sort by a related total with the framework's own filtered aggregate, in Rust | A list on SQLite sorts slowly by a sum, an average, a maximum or a minimum of a related resource with soft deletes, once it has thousands of records. Laravel Rust orders by a filtered count alone, and [rust#1536](https://github.com/laravel/rust-framework/issues/1536), which asked for the others, closed as not planned. If they come, Halogen's own subquery in `RelationFact::total` goes. The Forge would use it for what each writer was paid | S | |
| Firefox in the night's report | A fault that shows in Firefox alone reaches its users, as the cut values of a select column did ([#1393](https://github.com/halogenhq/halogen/pull/1393)), since the support policy has Firefox tried by hand. Running `reflow.spec.ts` and `joined-controls.spec.ts` against The Forge, beside WebKit and outside the check that a release waits for, would find it. To decide: whether the night takes the time | S | |

## Refused

Approval of a change by a second person, and a device that skips the second factor. A PWA, chunked uploads, camera capture, a page builder, SQL Server, an HTML source button and replacing the layout's markup. Codemods, an LTS line, a metrics API and an eject command.
