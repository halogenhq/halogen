# P60: Page discussions

- **Status:** in progress
- **Effort:** about 8 d (estimate)
- **Source:** `roadmap/research/filament-spec-2026-12-05.md` (section 3.8, S-CA-09 and S-CA-10); Filament's `specification/collaboration-and-agents.md` at `bc124d5` (§ Page discussions); D55

- **Milestone:** M6
- **Depends on:** P13 (database notifications), P38 (T38.1's broadcasts and channel authorization), P22 (policies and record pages), P34 (custom pages), P53 (the host-generated store pattern), P31 (the sanitizing Markdown renderer)
- **Priority:** must-v1 (D55)
- **Goal:** the people who may read a record or a page can talk about it there: read, post, reply and mention one another, live, with notifications that never tell anyone something they may not read. A discussion belongs to the context the application chooses, a record or a page, and needs no channels, direct messages or central inbox, as the specification bounds it.

| Task | Scope | Owns | Status |
|---|---|---|---|
| T60.1 | **Store and context (S-CA-09).** See the notes below. | `rust/halogen/src/discussions/{mod,store,context}.rs` (new), `rust/halogen-macros/src/discussion.rs` (new), `rust/halogen/src/console/install/**`, `rust/halogen/src/console/prune.rs`, `rust/halogen/src/panel/**`, `rust/halogen/src/http/routes/**`, `rust/halogen/src/http/handlers/discussions.rs` (new) | done |
| T60.2 | **The discussion UI.** See the notes below. | `packages/react/src/components/discussions/**` (new), `packages/react/src/pages/Resources/{View,Edit}.tsx`, `packages/react/src/pages/Pages/**`, `rust/halogen/resources/lang/en.json` (`discussions.*`) | done |
| T60.3 | **Mentions and notifications without disclosure (S-CA-10).** See the notes below. | `rust/halogen/src/discussions/{mentions,notifications}.rs` (new), `packages/react/src/components/patterns/mention-list.tsx` (new) | done |
| T60.4 | **Test kit, docs and demo (D35).** `halogen::testing` asserts a message's notifications with `assert_discussion_notified(&user)` and `assert_not_notified(&user)` over the framework's notification fake, and its broadcast with T38.1's fake; the guide page `discussions.md`. Demo: see the notes below. | `rust/halogen/src/testing/**`, `docs/{rust,go}/realtime/discussions.md` (new), `rust/examples/demo/src/admin/{mod,resources/posts,resources/issues}.rs`, `rust/examples/demo/src/models/{post,issue}.rs` (the policies' `discuss`), `rust/examples/demo/tests/posts/discussions.rs` (new), `conformance/browser/discussions.spec.ts` (new), `rust/examples/demo/README.md` | done |
| T60.5 | **A notification's link that its recipient can open.** See the notes below. | `rust/halogen/src/discussions/{context,notifications}.rs`, `rust/halogen/src/http/handlers/discussions.rs`, `docs/{rust,go}/realtime/discussions.md`, `rust/examples/demo/tests/posts/discussions.rs` | done |
| T60.6 | **Mail as the host configures it.** See the notes below. | `rust/halogen/src/discussions/notifications.rs`, `rust/halogen/src/panel/**`, `docs/{rust,go}/realtime/discussions.md`, `rust/examples/demo/src/admin/mod.rs`, `rust/examples/demo/tests/posts/discussions.rs`, `rust/examples/demo/README.md` | done |
| T60.7 | **Go's tests of a pruned thread and a lost membership.** `halogen:prune` drops the thread of a post that is gone (`go/discussions.go`), and a mentioned reader who leaves the title before the delivery gets nothing (`go/discussion_context.go`); no Go test runs either, as Rust's `a_thread_goes_with_its_post_and_the_others_stay` and `a_mention_requires_membership_at_posting_and_delivery` do. Demo: a post's review thread. | `go/examples/demo/tests/posts/discussions_test.go` | todo |

**T60.1 notes**
- **Host-generated, as P53's log.** `#[derive(halogen::DiscussionStore)]` and `halogen:install --discussions` write the model and the `halogen_discussion_messages` migration: a ULID, the context's type and key, an optional parent message for a reply (one level), the author, the body as Markdown, its mentions, and the edited and deleted times. Halogen ships no table of its own and no schema the host must keep.
- **Context.** `#[halogen::resource(.., discussions)]` gives each record a discussion on its View and Edit pages, keyed by the resource and the record; `#[halogen::page(.., discussions)]` gives a custom page one. In a tenant panel, P16 keys them under the tenant and moves their routes with the others.
- **Access.** Reading a discussion needs what reading its context needs: the record's `view`, or its `update` where the user reaches the record through its Edit page alone (The Forge's contributors, whom the policy keeps off the View page), or the page's access. Posting and replying need the policy's `discuss`, which defaults to that read access; editing or deleting a message is its author's, and a moderator's with `moderate_discussion`. Every request checks them again, so a user who loses access to a post loses its discussion.
- **Routes.** `GET` and `POST {panel}/{resource}/{key}/discussion`, `PATCH` and `DELETE` on a message, under the panel's middleware; the page's at `{panel}/{page}/discussion`. Messages page by cursor, newest last. `halogen:prune` deletes the messages of records that no longer exist.

**T60.2 notes**
- **Where.** A Discussion button with the unread count in the record page's header opens a side sheet, full screen below `sm`, beside the form or the infolist; the user keeps editing while it is open. The count reads from the last message each user saw.
- **Live.** New messages arrive through T38.1's private channel `halogen.{panel}.{slug}.{key}`, authorized by the context's `view`, as IDs only, and the sheet reloads them as the user; without broadcasting, the sheet polls while it is open.
- **Composer and messages.** Markdown with the panel's sanitizing renderer (P31), without raw HTML, links only through its allow-list; replies one level deep; the composer keeps a draft per context across visits with Inertia's remembered state (D33).
- **Accessibility.** New messages are announced in a polite live region, the composer keeps focus after sending, and the sheet passes axe.

**T60.3 notes**
- **The picker offers only readers.** Typing `@` lists users who may read the context, checked through the policy for each candidate, capped and searched on the server; a user who can't read it is never offered.
- **A mention grants nothing.** A mention of a user who can't read the context, typed or forged, notifies nobody, and the author is told who wasn't notified. Notifications go through P13's database notifications, with mail as the host configures it, and are checked again when they are delivered, so a queued notification to someone who has lost access is dropped.
- **Nothing beyond access.** A notification names the context by its record title (P50 T50.6) and links to it; a reply notifies its thread's participants under the same check.

**T60.4 notes**
- **Demo.**
  - **Posts:** a post's review thread. Bao Le (Contributor) asks his reviewer about a cut; Minh Nguyen (Editor) replies and mentions the reviewer, who gets the bell's notification. Mentioning another contributor, who can't read Bao's post, notifies nobody and says so.
  - **Issues:** the next newsletter issue's planning thread among editors.
  - The assistant joins these threads in a phase after P56 (D51).
  - **Seeded threads.** Bao's posts are Minh's to review, so in the seeded review thread of "WebAssembly components in practice" Bao asks Minh, and Minh mentions Linh Tran (Admin), the editor-in-chief, who gets the bell's notification.

**T60.5 notes**
- **Found by T60.4.** A discussion notification links to the record's View page (`/{slug}/{key}`) for every recipient, but a user who reads the record through its edit page alone can't open it: a reply in a post's review thread notifies its writer, and The Forge's contributors open no View page, so Bao's "Open" answers `403`. The link should be the page that each recipient may open, the View page or else the edit page, decided as the delivery checks the recipient's access.

**T60.6 notes**
- **Found by T60.3.** The goal's notifications go through P13's database notifications "with mail as the host configures it", and only the database delivers: `DiscussionChannel` stores each notification in the user's database notifications after its recheck, and nothing mails it. The host should choose, per panel, to mail a mention or a reply too, under the same recheck at delivery, with the same Open link. Demo: the editors of a post, who The Forge mails when a contributor asks them in a review thread.
- **Built.** `Panel::discussion_mail([DiscussionReason::Mention | Reply])`. Once `DiscussionChannel` has stored a notification, it queues a `halogen::discussions::SendDiscussionEmail` (three attempts) that holds the user's key and the notification, not a rendered email: as the worker runs it, it loads the user again, checks the panel's access and the discussion's read access again, and only then sends the `DiscussionEmail` with the Open link of the page they reach then. A queued framework email would have kept the title and the excerpt past a revocation while it waited or retried. `DiscussionMailAssertions` reads the sent emails; `tests/posts/discussions.rs` checks the mail of a mention, a reviewer demoted before the delivery, and one demoted while his email waits (`queue::fake().only::<SendDiscussionEmail>()`).

**Acceptance**
- A contributor reads and posts in his own post's discussion and gets a `404` on another writer's (feature test).
- A mention of a user who can't `view` the post sends no notification, and the author sees who wasn't notified (feature test).
- A queued notification to a user who lost access before delivery is dropped (feature test with `queue::fake()`), and so is a queued email to a user who lost access while it waited (feature test).
- A second browser sees a new message without reloading, and the sheet announces it (E2E).
- A message's body with `<script>` renders as text, and a `javascript:` link is dropped (Vitest and feature test).

**Design notes**
- **Why contexts, not channels:** the specification bounds discussions to an application-defined context and requires no hub; a record's policy already says who may read it, so the discussion reuses it instead of a membership list.
- **Why the host's table:** as P53's log, the host owns its data and its migrations, and the `halogen` crate stays without a database driver.
- **Shared wiring.** P60 runs in wave Q beside P51, P61 and P62, which share `panel.rs`, `routes.rs`, `install.rs`, `prune.rs`, `rust/halogen-macros/src/lib.rs`, `rust/halogen-macros/src/args/**`, `en.json` and the demo's `admin/mod.rs` and `README.md`; the README's scheduling notes give each to one lane. P16, in wave R after it, moves its routes under the tenant.
