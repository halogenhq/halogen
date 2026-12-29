# The toolbox, the assistant and the screens

Paths start at `rust/halogen/src/` unless they name another directory.

Apply the user's resource scope, policies and field access to every tool call, including calls with arguments from saved queries or messages. Check the tools against `docs/ai-and-api/mcp-server.md#ai-tools` and the assistant's stream against `docs/shared/assistant-protocol.md`.

## Toolbox

Follow the `Toolbox` in `ai/tools/` from the panel, user, grant and actions to the underlying operation. Describe the tool's input and result. Reuse the existing reads, writes and actions so the tool respects the same tenant and record scopes.

In `ai/access.rs`, `ai::can` checks what `ResourceHooks::ai` exposes, the credential grant and the applicable policy. Keep field paths in a correctable `ToolError`. A closed resource and a record outside the scope both look missing. Exclude withheld data from searches, summaries and shared forms too.

Ask for `Approval` after checking access. MCP uses `Confirmation` for irreversible operations. The assistant uses `Answered` for every write and can offer undo when an action supports it. Declining must leave the resource unchanged.

## Screens in an AI client

The panel's MCP server offers `show-screen` to a client that declares MCP Apps. In `mcp/server.rs`, `draws` reads the declaration of a `2026-07-28` request, or the `Mcp-Session-Id` that `initialize` gave to an older client. The ID opens nothing that a client couldn't declare, so nothing signs or stores it. Tell no other client about resources or the extension.

`screens/card.rs` resolves the parts and `records/card.rs` builds each part's data. Send only what a program reads. Where the resource withholds a field, leave out what the host's functions compute of a record, since they may read it. `mcp/screens.rs` builds the document once for each locale, with the words and the registered colors in it and nobody's data. Its address holds the hash of all three.

## Assistant runs

Reserve `Panel::assistant` for the host. Register the conversation models with `conversations::<C>()` and the `ConversationStore` derive. Share `panel.assistant` only with an admitted user who has a provider, outside impersonation and within a tenant when required.

| Files in `assistant/`                      | Responsibilities                                                                     |
| ------------------------------------------ | ------------------------------------------------------------------------------------ |
| `mod.rs`                                   | Admission, rate, daily budget, step limit, retention, instructions and panel actions |
| `settings.rs`, `provider.rs`, `providers/` | `AI_PROVIDER`, provider selection, step types and the three providers' wires         |
| `conversation.rs`, `store.rs`              | `Assisted`, message checks, persistence, sending, approval, following and stopping   |
| `run.rs`, `steps.rs`, `calls.rs`           | Background work, model history, tools, proposals and approved calls                  |
| `stream.rs`, `transcript.rs`               | UI message chunks and replay from the stored answer                                  |

Append host instructions after Halogen's. Keep tool order stable. Start with the reachable toolbox and screen composition. Include `get-shared-context` only for shared context and `suggest-edits` for a shared form. Retry transient provider failures only before the first event, with three attempts in total. Redact known keys in provider errors and keep gateway credentials out of settings diagnostics.

Start background work with `Run::start` under `Origin::Assistant`. Save progress and a one-second heartbeat on the answer row. Use conditional writes so a stop from another server takes effect. Stream to the initial caller over a channel and allow reconnection through `stream::follow`. Treat a running answer silent for over thirty seconds as interrupted. A competing message during a run gets 409.

End a step that proposes writes with the frozen calls, target records and versions. Allow an hour to answer. Resume only the same waiting round, once, through the store's conditional `resume`. A competing request that lost the round gets 409. Recheck approved calls through the toolbox. Sending a message instead declines pending proposals. In `http/routes/assistant.rs`, omit `WriteSession` on conversation streams and age the flash normally on a call's screen page.

## Screens

Use `screens::place` for both conversations and screens. Include the panel's domain and path and the current tenant key. Keep an owner's conversations private. When pruning, exclude panels mounted at nested paths and their tenants.

The `show-screen` tool composes tables, figures, charts, records, widgets and text. Register persistence with `screens::<S>()` and `ScreenStore`. Encrypt the title and queries with the application key. Resolve the queries for each viewer. A shared screen must never reuse the author's results for another user.

Follow `screens/resolve.rs` for part queries, limits and `Faults` with paths the model can correct. Observe the contract's bounds on parts and figures. Group chart results beyond the first 49 into Other. Limit tables to allowed page sizes. Show an unavailable part when the viewer lacks access.

Check ownership in `http/handlers/screens.rs` and sharing permission for changes the team will see. A copy starts private and unpinned. Use `screen_calls.rs` for a conversation's screen and `screen_parts.rs` for a saved part's data. Group pinned entries under Screens. Exercise a query without a provider or conversation through `resolve_screen` in the test kit.
