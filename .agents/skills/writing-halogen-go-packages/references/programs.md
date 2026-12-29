# The MCP servers, the HTTP API and the assistant

Paths start at `go/` unless they name another directory.

Keep the two MCP servers separate. The development command describes a local application. The panel server acts for an authorized user.

## Development tools

Guard `halogen:mcp` with the `halogen_dev_mcp` build tag. `development.go` exposes panel hooks through `internal/development`. `development_docs.go` embeds `docs`, CI's copy, behind the tag. Keep tool handling and docs search in `internal/devmcp` and isolate SDK imports in `console/mcp.go` and `internal/devmcp/stdio`. A host that omits the tag can leave out the transport and embedded docs.

Check `conformance/dev-mcp` at the repository root. `server.json` defines tool names, inputs and answers. Change both embedded copies with it. Use `cases.json` for calls and `search.json` for docs search. Apply `internal/redaction` so tool answers omit the same private values as schema snapshots. Exercise tools directly with `halogentest.NewDevMCP`.

## Panel tools and HTTP API

A host registers `mcp.New()` to serve panel tools. Keep the transport in `internal/mcpserver` and pass calls, tasks and answers through `internal/mcpwire`. Trace a call from `mcp_*.go` to `tools.go`. Match tool names, inputs and errors to `docs/ai-and-api/mcp-server.md#ai-tools`. Use `toolError` from `tools_errors.go` to tell callers what to correct. Exercise the routes with `halogentest.NewMCP`.

Check settings for `ai`, `api` and `mcp` in `ai_access.go`. Follow credentials, scopes and limits into `ai_server.go` and `ai_operations.go`. For tokens and consent, read `ai_account.go`, `oauth_consent.go`, `oauth_servers.go` and `internal/oauth`. Check which servers the token covers.

A `toolbox` serves a `caller` with a user and an `ai.Grant`. The assistant and MCP share `tools*.go`. The HTTP API and the tools share resource operations in `exposed*.go`. Use the same reads, `store` and `update` for writes, and `actionRun` for actions. Each call carries its own selection and query. Two list calls within one assistant run can search different terms.

Check resource exposure, credential scope, policy, tenant and record scope. Neither `AI` nor `API` exposes anything by default. `bindAdditions` applies the host's `OpenToAI` for each panel in `p.ai.exposures`, and `resource.exposure` reads the result. A closed resource and an out-of-scope record both appear missing. Respect hidden fields when filtering, aggregating or sharing a form too.

`mcp_screens.go` offers `show-screen` to a client that declares MCP Apps, or whose session's ID says that it did at `initialize`. That ID opens nothing that a client couldn't declare. `screens_card.go` sends only what a program reads, and leaves out what the host's functions compute of a record where the resource withholds a field. The document comes from the renderer's `Screen`, holds nobody's data, and has its hash in its address.

Ask for confirmation after access checks. MCP confirms destructive calls and actions requiring confirmation. The assistant sets `asksEveryWrite` to propose every write. Include only authorized records in a bulk proposal. At approval check the frozen call again.

## Assistant conversations and screens

Configure `Panel.Assistant(assistant.New())` and supply the required store through `Panel.Conversations`. `assistant.NewConversations` encrypts titles and messages. Pass the result of `assistant.NewScreens` to `Panel.Screens` for saved queries.

- **Providers.** A provider implements `assistant.TextProvider`. See `NewAnthropic`, `NewOpenAI` and `NewOpenAICompatible` in `assistant`. Explicit `Provider` and `ProviderFunc` settings take precedence. `registerAI` uses `providers.FromEnv` to read `AI_PROVIDER`. An unset value selects none. Without a provider in code, a bad setting leaves the assistant off and the doctor reports it.
- **Requests.** `assistantProp` exposes `panel.assistant` only with access, a provider, the required tenant and no impersonation. Use `reading(route)` for `assistant.conversations.*` routes so streams release the session lock. A full visit to a call's screen ages the flash. Follow `docs/shared/assistant-protocol.md` for the wire.
- **Runs.** Start work with `web.Request.Background` in `assistant_run.go`. Set the origin kind to `schema.ActivityOriginKindAssistant` and identify the conversation on writes. Allow one active run per conversation. Save completed parts and a heartbeat every second on the answer row. `assistant_follow.go` lets another server follow or stop the run. A running answer silent for over 30 seconds reads as interrupted.
- **Limits.** Allow five minutes per run, eight calls per step, twenty per run and four concurrent reads. Count `RateLimit` by user and panel. `DailyTokenBudget` counts the user's tokens across the store's panels and tenants from the start of the panel's day. `halogen:prune` applies `Retention` to conversations and keeps two days of usage.
- **Calls.** Keep tool order stable for provider prompt caching. Append `show-screen` after shared tools, `get-shared-context` for shared context and `suggest-edits` for a shared form. Read `screens_show.go`, `assistant_shared.go` and `assistant_suggestions.go`. Put Halogen's instructions before the host's.
- **Approval.** End a step that asks to write with proposals valid for an hour. Describe each operation in `assistant_proposals.go`. In `assistant_approvals.go` accept one answer for each pending proposal and run approved calls through the toolbox.
- **Screens.** Persist the query. In `screens_resolve.go` resolve each part as the viewer and report faults at that part's path. Use `screens.part.unavailable` when a saved part is inaccessible. Only the owner can edit a saved screen. `screensNavigation` groups pinned screens under Screens.
