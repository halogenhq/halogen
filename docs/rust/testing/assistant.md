---
title: Test the assistant
description: Script provider replies and verify assistant tools, approvals, shared context and budgets.
type: how-to
related:
  - testing/index
  - concepts/type-safety
  - concepts/writes
prerequisites:
  - testing/set-up
roadmap: [P56]
---

Test assistant behavior without calling a real provider. Configure the [assistant](../integrations/assistant.md) and [feature tests](set-up.md) first.

## Provider replies

Use `halogen::testing::fake_assistant()` to script replies through the framework HTTP fake. Chain `reply_with_tool_call("list-records", json!({..}))` and `then_text(..)` to exercise a tool turn and its resulting reply. Keep fixture arguments tied to your declared resources.

## Tools and approval

Check tool arguments with `assert_assistant_called::<ListRecords>(..)`, then verify write approval with `assert_approval_requested()`. Test refusal as well as acceptance and inspect storage after each decision. Tools run in-process with four scopes, constrained by resource access and user policies, and record origin `Assistant`.

## Context and composed results

Use `assert_context_sent(..)` to check provider context. Records enter context only after the user shares them. `assert_rendered::<OrderResource>()` checks resolved resource output; `assert_suggested(..)` checks proposed form edits.

`reply_with_composition(..)` supplies a screen of tables and widgets. Resolve it as the user and verify inaccessible fields and resources are excluded.

## Budgets and failures

Script repeated tool replies to exercise the configured request rate and daily token budget. Check the user-facing stop result and verify no unapproved write ran. Include provider failures and denied tool calls, using the application’s configured limits rather than a live provider’s changing behavior.

## Helpers

The assistant's fake sits beside the [testing helpers and assertions](reference.md) of the rest of the panel.

| Helper | Does |
|---|---|
| [`fake_assistant()`](#provider-replies) | Scripts the assistant's provider with no network |

## See also

- Explanation: [The life of a write](../concepts/writes.md)
- Testing: [Test authorization](authorization.md)
- Testing: [Test the MCP server](mcp.md)
