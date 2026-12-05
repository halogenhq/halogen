# P56: Generative UI and the assistant

- **Status:** todo
- **Effort:** about 20 d (estimate)
- **Source:** `docs/research/ai-and-mcp-2026-12-05.md` (sections 6 and 7); D46, D50, D51

- **Milestone:** after v1 (D53)
- **Depends on:** P55 (the tools, the access check and the confirmation), P44 (the Precision design, D45), P11 (typed aggregates, charts and stats), P49 (T49.5's `TableSource`, T49.6's saved views store), P42 (the command palette), P18 (the schema corpus), P34 (schema pages), P47 (code splitting)
- **Upstream:** U41 (the framework's AI package). It doesn't gate the phase: until it lands, the assistant's provider layer is rig-core behind Halogen's configuration (D38's first case, D51).
- **Priority:** must-v1 (the maintainer's decision of 2026-12-05, D46, D50, D51)
- **Goal:** the AI composes interfaces from Halogen's own catalog, never code: the panel's real tables, records, forms and charts render inside Claude, ChatGPT and VS Code through MCP Apps, and in the panel an assistant on the host's own provider answers questions, acts through the same tools and rules as MCP, and builds screens and dashboards on request that the user can save beside the declared pages. Taylor Otwell's stated direction for a first-party admin is "a mix of generative UI and fixed" (D46); Filament, Nova and React-Admin ship neither.

| Task | Scope | Owns | Status |
|---|---|---|---|
| T56.1 | **MCP App views.** See the notes below. | `packages/react/src/mcp-app/**` (new), `packages/react/vite.config.ts` (the entry), `crates/halogen/src/mcp/app.rs` (new), `crates/halogen/dist/**`, `packages/react/package.json` (`@modelcontextprotocol/ext-apps`) | todo |
| T56.2 | **The composition schema.** See the notes below. | `crates/halogen-schema/src/composition.rs` (new), `crates/halogen-schema/fixtures/components/composition/**` (new), `crates/halogen/src/composition/{mod,resolve}.rs` (new), `crates/halogen-macros/src/resource.rs` (the runtime column registry) | todo |
| T56.3 | **Generated screens.** `render-view`, an MCP tool under the `read` scope whose input schema is T56.2's, returns the resolved screen with T56.1's view. In the panel, the assistant's compositions open as a page, `{panel}/screens/preview` and `{panel}/screens/{id}` (`screens::show`, the Inertia page `Halogen/Screens/Show`), with Refresh, Save, Share with the team and Pin to navigation. A saved screen keeps its composition, never its data: each visit resolves it again for the viewer, so a colleague sees what their own policies allow, and a part that names something no longer declared shows a notice in its place. Screens use T49.6's saved views store if its shape holds them, or a store of their own beside it, decided when the task starts; pinned screens are listed under "My screens" in the navigation. Demo: see the notes below. | `crates/halogen/src/composition/screens.rs` (new), `crates/halogen/src/http/handlers/screens.rs` (new), `crates/halogen/src/{panel,routes,navigation}.rs`, `packages/react/src/pages/Screens/Show.tsx` (new) | todo |
| T56.4 | **The assistant's server.** See the notes below. | `crates/halogen/src/assistant/{mod,provider,agent,stream,conversations}.rs` (new), `crates/halogen-macros/src/conversation.rs` (new), `crates/halogen/src/console/{install,prune}.rs`, `crates/halogen/Cargo.toml` (`rig-core`) | todo |
| T56.5 | **The assistant's UI.** See the notes below. | `packages/react/src/components/assistant/**` (new), `packages/react/src/components/command-palette.tsx`, `packages/react/src/layouts/app-layout.tsx`, `packages/react/package.json` (`@ai-sdk/react`), `crates/halogen/resources/lang/en.json` (`assistant.*`) | todo |
| T56.6 | **Test kit, docs and demo (D35).** `halogen::testing::fake_assistant()` scripts the provider's replies over the framework's HTTP fake (`client::fake()`), with no network: `.reply_with_tool_call("list-records", json!({..})).then_text("..")`; `assert_assistant_called::<ListRecords>(..)`, `assert_approval_requested()`; composition resolution has unit tests per rule and corpus fixtures (D31), rendered by Vitest with axe; the chat's parts have Vitest tests; the guide pages `generative-ui.md` and `assistant.md`, which say what reaches the provider. | `crates/halogen/src/testing/assistant.rs` (new), `crates/halogen/src/testing.rs`, `crates/halogen/docs/{generative-ui,assistant}.md` (new), `examples/demo/src/admin/mod.rs`, `examples/demo/.env.example`, `examples/demo/tests/pages/{screens,assistant}.rs` (new), `examples/demo/e2e/{assistant,screens}.spec.ts` (new), `examples/demo/README.md` | todo |

**T56.1 notes**
- **One view resource:** `ui://halogen/{panel}/view`, of type `text/html;profile=mcp-app`, holds Halogen's prebuilt catalog in an MCP App entry that speaks the ext-apps bridge through `@modelcontextprotocol/ext-apps`'s React helpers. `list-records`, `get-record` and `render-view` point at it with `_meta.ui.resourceUri`.
- **Data and schema:** the records stay in `structuredContent`, which the model reads; the view's schema (the table's columns, the infolist's entries, a screen) travels in `_meta`, which only the view reads.
- **Inside the view,** paging, sorting, filtering, opening a record, editing it in its form and running an action call the same tools through the bridge's `tools/call`, authorized and confirmed as every call is (D49): the server can't tell a click from a model's call, so a delete in the view still asks for confirmation.
- **Packaging, measured first:** a frame doesn't resolve relative chunk references, so the entry is either one file inlined by Vite's documented build options or hashed chunks loaded from the panel's own origin declared in `_meta.ui.csp.resourceDomains`. The task builds both, keeps the one that renders in Claude, ChatGPT and VS Code, and records why. No other domain is declared.
- **Theme:** the host's light or dark mode and size through `ui/initialize` and `host-context-changed`, on the Precision tokens (D45).

**T56.2 notes**
- **A closed catalog:** a `Composition` is a title and a tree of `Grid`, `Section`, `Tabs`, `Stat`, `Chart` (line, bar, area, pie), `RecordTable`, `RecordView` and `Markdown`. Each is a Rust type with ts-rs props, as every component is (D1, D2).
- **Queries, not data (D50):** `Stat` and `Chart` name a resource, filters, an aggregate (count, or sum, average, minimum or maximum of a numeric column) and a grouping (a date column bucketed by day, week, month or year, or an enum or relationship column); `RecordTable` names a resource, a subset of its table's columns, filters, a sort and a page size; `RecordView` a resource, a key and a subset of its entries. Nothing carries a number, a row or a URL of the model's.
- **Constrained, then checked:** a JSON Schema 2020-12, generated from the Rust types with schemars (which rmcp uses), is `render-view`'s input schema and the assistant's structured output. The server then resolves the composition for the viewer: every resource, column, filter, aggregate and action must be declared, reachable by the viewer's credential (P54 T54.1) and visible to them, and `without_fields` columns are refused (P55 T55.2). Each failure names its JSON path, so the model can correct it.
- **Typed at runtime too:** `#[halogen::resource]` generates a registry of the table's columns with their value types, so a column the model names resolves to P11's typed aggregate for that column, or to an error. A `sum` of a text column can't be written in Rust (P11 T11.2) and can't be resolved here.
- **Resolution produces the schema the catalog already renders:** stats and charts become P11's widgets, tables P49's `TableSource` over the resource's scoped query, record views the infolist. So a generated screen is rendered, accessible and themed exactly as a declared one.
- **Markdown** is rendered by the panel's sanitizing renderer, without raw HTML, and its links may only point inside the panel.

**T56.4 notes**
- **Off until configured:** `Panel::assistant(Assistant::new())` reads the `assistant` config section: `HALOGEN_ASSISTANT_PROVIDER` (such as `anthropic`, `openai`, `gemini`, `mistral`, `ollama` or `openai-compatible`), `HALOGEN_ASSISTANT_MODEL`, `HALOGEN_ASSISTANT_KEY` and `HALOGEN_ASSISTANT_URL`. Without a provider and key, the assistant's route and button don't exist. `Assistant::provider_using(|tenant| ..)` lets a tenant panel (P16) choose per tenant. Halogen ships no key and no service of its own (D51).
- **The provider layer:** rig-core with `default-features = false`, out of Halogen's public API, its HTTP sent through laravel-rust's HTTP client so the framework's fakes work. When U41's AI package lands, it replaces rig-core here and the configuration stays.
- **The route:** `POST {panel}/assistant` (`assistant::store`), under the panel's middleware with its session and CSRF, answers the AI SDK's UI message stream (`x-vercel-ai-ui-message-stream: v1`, SSE `data:` parts) through laravel-rust's `Streamed::channel` (`LR/docs/responses.md:467-503`).
- **The loop:** the system prompt holds Halogen's instructions, the resources' descriptions (P55 T55.2) and D49's rule that tool results are data; the tools are P55's, called in the process as the signed-in user, with a grant of all four scopes, so the resources' AI access and the user's policies decide; at most 10 steps a message. A write asks for the user's approval as a `tool-approval-request` part, and a destructive one runs only after the approval comes back with a signed state bound to the user, as T55.5's confirmation.
- **Conversations:** host-generated, as P53's log: `#[halogen::conversation(user = User)]` and `halogen:install --assistant` write the model and the `halogen_conversations` migration (a ULID, the user, a title, the messages as JSON, timestamps); only their owner reads them; `Assistant::retention(Duration)` and `halogen:prune` delete old ones.
- **Cost and abuse:** `Assistant::rate_limit(..)` per user and `Assistant::daily_token_budget(..)`, counted from the provider's reported usage; over either, the stream ends with a message that says so. Every tool call goes through P55 T55.6's limits and is logged with the origin `Assistant`.

**T56.5 notes**
- **Where:** a button in the topbar and "Ask the assistant" in P42's command palette open a side sheet, full screen below `sm`; it keeps the conversation across visits and lists past ones. This is the "AI query bar" of the Rust-first research's backlog.
- **The client:** `@ai-sdk/react`'s `useChat` on the route, code-split so a page that never opens it doesn't load it (P47).
- **Parts:** text rendered as sanitized Markdown; each tool call as a collapsed step ("Listed 12 posts in review"), expandable to its arguments and result; results rendered by the catalog (a records table, a record view); compositions inline with Open as screen; an approval as the panel's own confirmation modal (P8), naming what will change.
- **Accessibility and design:** new messages announced in a polite live region, focus kept in the composer, Stop while streaming, `prefers-reduced-motion` honored; the Precision tokens and components (D45, P44).

**Demo**
- **Screens:** Minh Nguyen (Editor) asks for "this week's posts in review with their reviewers, and posts per stage by section". The assistant composes a `RecordTable` of posts in `InReview` and a bar `Chart` of posts by stage and category. Minh saves it as "Review desk", shares it with the newsroom and pins it under Newsroom; Bao Le (Contributor) opening the shared screen sees only his own posts.
- **Assistant:** Chi Vo (Moderator) asks to "approve the pending comments on the Rust roadmap post that aren't spam". The assistant lists them, proposes `Approve` on eight, and Chi approves in the confirmation modal; the log reads "Chi Vo via the assistant".
- **MCP Apps:** in Claude, connected as in P54's demo, Linh Tran asks for the posts in review, and the Posts table renders inside the conversation; she opens one and publishes it from the view, after the confirmation.
- **Configuration:** `.env.example` leaves the provider unset, so the assistant is off by default; the feature tests and the E2E use the fake provider.

**Acceptance**
- A composition naming an undeclared column, a `without_fields` column, a column the viewer can't see or a resource outside their grant is refused with the path of each fault (feature test).
- A shared screen resolves per viewer: the Contributor's copy holds only his posts, and its chart counts only them (feature test).
- A chart's numbers equal the typed aggregate's for the same filters on every engine (feature test).
- With no provider configured, the assistant's route is absent and its button isn't rendered (feature test).
- The assistant's `delete-record` doesn't run until the approval returns with a valid signed state (feature test).
- Over the daily budget, the stream ends with the budget message and calls the provider no more (feature test).
- The MCP App view renders a table and a record from a tool result, with no undeclared domain in its CSP (Vitest, and a manual check in Claude recorded in the task).
- The chat sheet and a generated screen pass axe, and new messages are announced (E2E).

**Design notes**
- **Why Halogen's schema (D50):** it is already a declarative catalog that the server types and checks, and the pattern that A2UI and json-render standardise; no model-written code runs on the panel's origin, and a generated screen gets the panel's accessibility, theming and policies for free.
- **Why queries, not data:** the model can't invent figures or show what the viewer may not read, and a saved screen stays current.
- **Why the AI SDK's stream (D51):** a documented protocol with a maintained React client, typed tool parts and an approval part, which Laravel's own AI SDK emits; Inertia has no streaming chat primitive (D33).
- **Why the host's provider:** the host decides where its data goes and pays for it; Halogen neither sees the data nor holds keys.
- **Shared wiring.** `panel.rs`, `routes.rs`, `navigation.rs`, `resource.rs` (the macro), `install.rs`, `prune.rs`, `vite.config.ts`, `en.json` and the demo's `admin/mod.rs` are this phase's alone in wave U.
