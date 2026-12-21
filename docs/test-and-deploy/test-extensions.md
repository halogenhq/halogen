---
title: Test plugins, APIs and the assistant
description: Check extension contracts, exercise a client's permissions and script an assistant conversation through approval or refusal.
type: how-to
related:
  - test-and-deploy/set-up-tests
  - extending/build-a-plugin
  - integrations/mcp-server
  - integrations/http-api
  - integrations/assistant
---

Run a plugin's [conformance check](../extending/build-a-plugin.md) before testing the screens it adds. Shop checks Stock alerts with the renderer it uses in production.

::include[../../rust/examples/shop/docs/test-and-deploy/tests/samples/test_extensions.rs#test-and-deploy/test-extensions/1]{meta='title="tests/stock_alerts_plugin.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/test-extensions/tests/stock_alerts_test.go#test-and-deploy/test-extensions/1]{meta='title="tests/stock_alerts_test.go"'}

## Check a plugin

Test the registration your users run. When the plugin depends on a panel ID, configuration or tenant, supply that panel. Here the suppliers' panel has its own path.

::include[../../rust/examples/shop/docs/test-and-deploy/tests/samples/test_extensions.rs#test-and-deploy/test-extensions/2]{meta='title="tests/maintenance_banner.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/test-extensions/tests/suppliers_test.go#test-and-deploy/test-extensions/2]{meta='title="tests/suppliers_test.go"'}

### Test a plugin in isolation

:::rust
Use `plugin_app` in a separate test target with `database-sqlite` enabled. Keep the host application's authentication pages out of the target. Use `FixtureUser` for a basic login and `FixtureNotification` when the plugin needs database notifications.
:::

:::go
For a module created with `make:halogen-plugin --module`, build a `laraveltest` application with the plugin, its migrations and a test user. For database notifications, register `FixtureNotifications()` and add `FixtureMigrations` to the migrations.
:::

::include[../../rust/examples/shop/tests/plugin_crate.rs#test-and-deploy/test-extensions/3]{meta='title="tests/common/mod.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/test-extensions/module/maintenance_banner_test.go#test-and-deploy/test-extensions/3]{meta='title="maintenance_banner_test.go"'}

:::rust
Supply your own user type if the plugin distinguishes readers from editors.

::include[../../rust/examples/shop/tests/plugin_crate.rs#test-and-deploy/test-extensions/tests-own-user]{meta='title="tests/announcements.rs"'}
:::

### Check components, stores and renderers

Validate a [custom component's props](../extending/custom-components.md) against its generated schema. For props computed during a request, check the page that carries them.

::include[../../rust/examples/shop/docs/test-and-deploy/tests/samples/test_extensions.rs#test-and-deploy/test-extensions/4]{meta='title="tests/components.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/test-extensions/tests/components_test.go#test-and-deploy/test-extensions/4]{meta='title="tests/components_test.go"'}

Give `StoreFixtures` known keys, a search result, a sort field and a key outside the user's scope. Add create and update input for a writable store. Run :rust[`assert_store_conforms`]:go[`AssertStoreConforms`] against those fixtures. Test stale versions separately if the store supports them.

::include[../../rust/examples/shop/docs/test-and-deploy/tests/samples/test_extensions.rs#test-and-deploy/test-extensions/6]{meta='title="tests/rate_cards.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/test-extensions/tests/rate_cards_test.go#test-and-deploy/test-extensions/6]{meta='title="tests/rate_cards_test.go"'}

Check the renderer's embedded bundle. Run [frontend conformance](../shared/write-a-renderer.md#frontend-conformance) separately for rendering and accessibility. Use :rust[`assert_theme_conforms` and `assert_icon_set_conforms`]:go[`AssertThemeConforms` and `AssertIconSetConforms`] for your theme and icons.

::include[../../rust/examples/shop/docs/test-and-deploy/tests/samples/test_extensions.rs#test-and-deploy/test-extensions/7]{meta='title="tests/contract.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/test-extensions/tests/renderer_test.go#test-and-deploy/test-extensions/7]{meta='title="tests/renderer_test.go"'}

## MCP server [#mcp]

Start with a read token. Inspect the offered tools before calling one. Check the structured result and use :rust[`assert_untrusted`]:go[`AssertUntrusted`] for text supplied by a record.

::include[../../rust/examples/shop/docs/test-and-deploy/tests/samples/test_extensions/mcp.rs#test-and-deploy/test-extensions/mcp-1]{meta='title="tests/mcp.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/test-extensions/mcp/tests/mcp_test.go#test-and-deploy/test-extensions/mcp-1]{meta='title="tests/mcp_test.go"'}

For a destructive operation, decline first and verify the record still exists. Accept a fresh request, then try the same confirmation again. Expect `invalid_confirmation`.

::include[../../rust/examples/shop/docs/test-and-deploy/tests/samples/test_extensions/mcp.rs#test-and-deploy/test-extensions/mcp-2]{meta='title="tests/mcp.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/test-extensions/mcp/tests/confirmation_test.go#test-and-deploy/test-extensions/mcp-2]{meta='title="tests/confirmation_test.go"'}

Set :rust[`capabilities`]:go[`Capabilities`] to test URL elicitation or a client without confirmation support. Check `confirmation_unavailable` when the client can't confirm. To distinguish failures, check the HTTP status for authentication, the JSON-RPC code for an invalid request and the tool error for a stale record. For queued tools, capture the task ID with :rust[`assert_task_started`]:go[`AssertTaskStarted`], poll with :rust[`task`]:go[`Task`] and exercise :rust[`cancel_task`]:go[`CancelTask`].

## HTTP API

Enable the [API](../integrations/http-api.md) on the test panel. Give the client read and write scopes. Read a record and pass its `ETag` back as `If-Match`.

::include[../../rust/examples/shop/docs/test-and-deploy/tests/samples/test_extensions/http_api.rs#test-and-deploy/test-extensions/http-api-1]{meta='title="tests/api.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/test-extensions/http-api/tests/api_test.go#test-and-deploy/test-extensions/http-api-1]{meta='title="tests/api_test.go"'}

Check a missing tag (`428`), invalid input (`422` with the field's JSON pointer) and a stale tag (`412`). Read the saved order to confirm which request succeeded.

::include[../../rust/examples/shop/docs/test-and-deploy/tests/samples/test_extensions/http_api.rs#test-and-deploy/test-extensions/http-api-2]{meta='title="tests/api.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/test-extensions/http-api/tests/problems_test.go#test-and-deploy/test-extensions/http-api-2]{meta='title="tests/problems_test.go"'}

An action needs the actions scope. Check `403` without it. With it, compare the returned keys and outcomes against the selection and its exclusions.

::include[../../rust/examples/shop/docs/test-and-deploy/tests/samples/test_extensions/http_api.rs#test-and-deploy/test-extensions/http-api-3]{meta='title="tests/api.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/test-extensions/http-api/tests/problems_test.go#test-and-deploy/test-extensions/http-api-3]{meta='title="tests/problems_test.go"'}

| Option | Rust | Go | Does |
|---|---|---|---|
| Grant | `scopes`, `only`, `only_tenants` | `Scopes`, `Only`, `OnlyTenants` | Restricts operations, resources and tenants. Test a foreign record for `404`. |
| Existing token | `token` | `Token` | Exercises a specific credential. |
| Discovery | `openapi`, `search` | `OpenAPI`, `Search` | Checks the description and search results. |
| Queued action | `assert_accepted`, `run` | `AssertRunQueued`, `Run` | Checks `202` and follows `Location`. |

For a request outside the helpers, use :rust[`request`, `header` and `json`]:go[`Request` and `WithHeader`]. Verify that a token limited to one resource can't use another. Run queued jobs before checking final outcomes.

:::rust
Capture the run with `queue::fake()`, execute the jobs and finish the batch callback. Poll the URL from `Location` again.
:::

:::go
Choose `laraveltest.Queue("database")` and run `client.Command("queue:work --stop-when-empty")` before polling the run again.
:::

## Assistant

Script the provider's tool call and reply before sending a message. Use :rust[`Reply::calls` for several calls and `Reply::step`]:go[`CallsReply` for several calls and `StepReply`] for text followed by calls. Check what the provider received, including the absence of fields excluded from AI access.

::include[../../rust/examples/shop/docs/test-and-deploy/tests/samples/test_extensions/assistant.rs#test-and-deploy/test-extensions/assistant-answer]{meta='title="tests/assistant.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/test-extensions/assistant/tests/answer_test.go#test-and-deploy/test-extensions/assistant-answer]{meta='title="tests/assistant_test.go"'}

Check the proposal while the order is still open. Approve it once. Repeating approval should return `409`.

::include[../../rust/examples/shop/docs/test-and-deploy/tests/samples/test_extensions/assistant.rs#test-and-deploy/test-extensions/assistant-approval]{meta='title="tests/assistant.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/test-extensions/assistant/tests/approval_test.go#test-and-deploy/test-extensions/assistant-approval]{meta='title="tests/assistant_test.go"'}

Decline a delete and check the record again.

::include[../../rust/examples/shop/docs/test-and-deploy/tests/samples/test_extensions/assistant.rs#test-and-deploy/test-extensions/assistant-decline]{meta='title="tests/assistant.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/test-extensions/assistant/tests/decline_test.go#test-and-deploy/test-extensions/assistant-decline]{meta='title="tests/assistant_test.go"'}

Share only the context the task needs. Use :rust[`share_record`, `share_list`, `share_selection` or `share_form`]:go[`ShareRecord`, `ShareList`, `ShareSelection` or `ShareForm`]. Inspect the provider's next step after `get-shared-context`.

::include[../../rust/examples/shop/docs/test-and-deploy/tests/samples/test_extensions/assistant.rs#test-and-deploy/test-extensions/assistant-shared-context]{meta='title="tests/assistant.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/test-extensions/assistant/tests/shared_context_test.go#test-and-deploy/test-extensions/assistant-shared-context]{meta='title="tests/assistant_test.go"'}

Test a rate limit (`429`) separately from a provider failure. For token budgets, add :rust[`usage`]:go[`Usage`] to a reply. For cancellation, hold a reply with :rust[`held`]:go[`Held`], stop the run and release it. Follow the conversation to check the final message. Resume it by ID with :rust[`in_conversation`]:go[`InConversation`].

::include[../../rust/examples/shop/docs/test-and-deploy/tests/samples/test_extensions/assistant.rs#test-and-deploy/test-extensions/assistant-limits]{meta='title="tests/assistant.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/test-extensions/assistant/tests/limits_test.go#test-and-deploy/test-extensions/assistant-limits]{meta='title="tests/assistant_test.go"'}
