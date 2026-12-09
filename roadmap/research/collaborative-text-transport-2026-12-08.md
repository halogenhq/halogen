# Collaborative text's transport, measured (2026-12-08)

- **Status:** decided on 2026-12-08 for P61 T61.2. The maintainer delegated the sign-off that `roadmap/research/filament-spec-2026-12-05.md` (section 7) asks for: measure both routes, choose by the numbers, and record the measurements, the choice and its reason here before T61.2 builds on it.
- **Question:** whether the Yjs updates of a collaborative rich editor travel as client events on a channel, which Reverb relays without the application, or through an HTTP sync route that stores each update and broadcasts it.
- **Method:**
  - `examples/demo/benches/collaborative-text/measure.mjs` runs two TipTap editors in jsdom, each with its own `Y.Doc`, wired so that each update of one reaches the other, and records every update the first one writes. It prints the tables below: `node benches/collaborative-text/measure.mjs` in the demo, after `npm ci` at Halogen's root.
  - The post is The Forge's longest seeded post, "A field guide to PostgreSQL 18" (its teaser, a section, the benchmarks table and the FAQ). The long article is a feature of 2,689 words built from the seed's own sentences, ten sections of four paragraphs. StarterKit's schema keeps the text of the table and the FAQ but not their own nodes, so the post's update is a little smaller than the panel's editor would write.
  - The yrs costs come from a scratch program on `yrs` 0.28.2 in the release profile, over the document the bench leaves after its paste and its typing, on an Apple M4.
  - Reverb's caps come from laravel-rust's docs (`LR/docs/websockets.md`, "Connection timeouts and limits", "Client events" and the `REVERB_MAX_REQUEST_SIZE` setting) and from its Reverb's source in `.claude/references/laravel-rust-framework/crates/reverb/src/reverb/` (`connection.rs`, `mod.rs`).
- **Versions,** read on 2026-12-08: `yjs` 13.6.33, `y-protocols` 1.0.7, `@tiptap/extension-collaboration` and `@tiptap/extension-collaboration-caret` 3.35.2 (each needs `@tiptap/core` and `@tiptap/pm` of exactly its own version, so the editor's TipTap moves from 3.35.1 to 3.35.2 with them), and `yrs` 0.28.2 on crates.io; laravel-rust 0.2.0.

## 1. Reverb's caps

| Cap | Default | What happens past it |
|---|---|---|
| `REVERB_APP_MAX_MESSAGE_SIZE`, a browser's WebSocket message | 10,000 bytes | The socket's `max_message_size` fails the read, and the connection closes (`Closing::Gone`): the sender loses every channel it holds, its presence and its live props, not only the one message. |
| `REVERB_MAX_REQUEST_SIZE`, a request to Reverb's HTTP API, which the application's broadcasts are | 10,000 bytes | A `413`, so the broadcast fails. |
| `REVERB_APP_RATE_LIMITING_ENABLED` | off | When on, a connection may send `REVERB_APP_RATE_LIMIT_MAX_ATTEMPTS` messages per window. |
| `REVERB_APP_ACCEPT_CLIENT_EVENTS_FROM` | `members` | `none` refuses every client event with the Pusher error `4301`. |

A managed Reverb's own limits stay unverified, so the design can rely on none above the defaults.

## 2. Measurements

Sizes are in bytes. A client event frame is the `client-` event a browser would send through Reverb, with the update in base64. A sync request is the update's bytes, and a broadcast request is the body the application would send Reverb's HTTP API to relay it. Bold is over the 10,000-byte cap.

| Scenario | Update | Client event frame | Sync request | Broadcast request |
|---|--:|--:|--:|--:|
| Longest post, initial content | 1,162 | 1,669 | 1,162 | 1,748 |
| Longest post, state a joiner fetches | 1,162 | 1,669 | 1,162 | 1,748 |
| Long article (2,689 words), initial content | 18,081 | **24,225** | 18,081 | **24,304** |
| Long article, state a joiner fetches | 18,081 | **24,225** | 18,081 | **24,304** |
| Pasting the long article into the post | 18,087 | **24,233** | 18,087 | **24,312** |

Typing 292 keystrokes, one transaction each, writes one update per keystroke of 20 to 31 bytes (p50 22), a client event frame of 145 to 161 bytes.

At 80 words a minute, about 6.7 keystrokes a second, the same keystrokes merged per interval:

| Interval (ms) | Keystrokes per message | Messages a second | Merged update p50 | Merged update max |
|--:|--:|--:|--:|--:|
| 100 | 1 | 6.7 | 22 | 31 |
| 250 | 2 | 3.3 | 33 | 41 |
| 500 | 3 | 2.2 | 44 | 51 |
| 1000 | 7 | 1.0 | 88 | 91 |

A caret's awareness update, with T38.3's member data (`{ id, name, avatarUrl }`) and the cursor's relative positions, is 289 bytes, a client event frame of 508 bytes.

The document after the paste and the typing is 19,571 bytes, and its state vector 9 bytes.

On the server, `yrs` merges a keystroke into that 19,571-byte state in 39 µs and the whole pasted article into it in 66 µs, and reads the stored state's vector in 19 µs.

Prose costs about 6.7 bytes a word in an update, so a client event frame passes 10,000 bytes at an update of about 7,350 bytes: a paste, or a first sync, of about 1,100 words.

## 3. The choice: an HTTP sync route that merges on the server

The document's updates go through an HTTP sync route of the panel, which merges each into the stored draft with `yrs` and broadcasts it to the document's other browsers. The carets, which are awareness and never stored, travel as client events on the document's channel.

- **Client events can't carry the document.** A paste or a first sync of a long article is 24 KB as a client event, more than twice the cap, and the cap closes the sender's whole connection rather than refusing the message. Any article longer than about 1,100 words could never sync, and chunking the updates would be a protocol of Halogen's own over Reverb.
- **The draft must reach the server anyway.** Client events bypass the application, so a document synced that way has no stored draft for the next browser to start from. A browser would still have to send the draft to the application, so the HTTP route is needed in either design, and only it sees every update.
- **Authorization per update.** The sync route checks `update` on the record and the field's own access on every request, where a channel checks once, when the browser subscribes.
- **The broadcast fits by a rule, not by luck.** The application relays an update inline when it is at most 6,000 bytes, whose broadcast request is under about 8,250 bytes; typing's updates are 20 to 91 bytes. A larger one, a paste or a big first content, is broadcast as a notice without the update, and each browser fetches what it lacks from the sync route by its state vector, over HTTP, where no Reverb cap applies.
- **Merging is cheap.** Under 70 µs per update on a long article, so the server keeps one merged state per document, which a joiner fetches in one request, rather than a log of updates to replay.
- **Rates.** A browser sends at most one sync request at a time and merges the updates written meanwhile into the next one, so a typist sends at most a request per round trip: about 6.7 a second on a fast local network, falling to one per round trip as latency grows, each under 100 bytes.
- **Carets stay client events.** They are 508 bytes, change with every selection, mean nothing once their user leaves, and need no storage, which is what client events are for. Where client events are off (`4301`), the text still syncs, without the others' carets, as the field focus already does.

`yrs` 0.28.2 joins `crates/halogen`'s dependencies for the merge (`merge_updates_v1`, `encode_state_vector_from_update_v1` and `diff_updates_v1`). It has no database driver, so the crate still builds without one.
