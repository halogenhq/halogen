---
title: Test the assistant
description: Script a Go panel's assistant provider, then check its tool calls, the writes it proposes, what reaches the model, and its limits.
type: how-to
related:
  - integrations/assistant
  - testing/mcp
  - getting-started/how-it-works
  - testing/reference
prerequisites:
  - testing/set-up
---

The [assistant](../../integrations/assistant.md) runs its tools in your application, as the user who asks. A test replaces its provider with a script, so it needs no key and no network, and checks what the tools did. Set up [feature tests](set-up.md) first.

## Script the provider

`halogentest.FakeAssistant(t, client)` answers every step of the panel's assistant with the next reply of its script, for the rest of the test. `CallReply` makes a tool call, and `TextReply` ends the answer with its words. `halogentest.NewAssistant(t, client, "/admin", &user)` holds one conversation through the panel's routes: the first `Send` opens it, and each `Send` reads the answer's stream to its end.

::include[../../../go/examples/shop/docs/testing/assistant/tests/answer_test.go#testing/assistant/answer]{meta='title="tests/assistant_test.go"'}

The answer's assertions read the stream as the browser does. `AssertStatus` checks where the answer ended, `AssertToolCalled` that a call of the tool ran, and `AssertText` that the answer's words hold the text. A tool is its wire name, such as `"list-records"`.

The fake records each step that the assistant sent. `AssertSent` passes when one step matches, which `halogentest.StepContains` reads whole, and `AssertNotPrompted` fails when any step holds the text, in its instructions, its messages, its tools or a tool's result. The orders' `AI` function keeps `Notes` from every AI client, so the order's note never reaches the provider.

A step that the script has no reply for fails the test.

## Check a proposed write

Every write that the assistant makes waits for its user. The answer ends `MessageStatusAwaitingApproval` with a proposal, and nothing runs until the user answers it. `AssertProposed` names the tool and the titles of the records that the proposal shows, in order.

::include[../../../go/examples/shop/docs/testing/assistant/tests/approval_test.go#testing/assistant/approval]{meta='title="tests/assistant_test.go"'}

`Approve` answers every proposal that waits and reads the stream that goes on: the frozen call runs as the user, under the policies and the action's own checks, and the script's next reply closes the answer. A second approval of the same proposal answers `409`.

`Decline` sends the user's reason with the refusal, or none when it is empty. The call never runs, and the model reads the reason in its next step.

::include[../../../go/examples/shop/docs/testing/assistant/tests/decline_test.go#testing/assistant/decline]{meta='title="tests/assistant_test.go"'}

A call that the user's policies refuse proposes nothing. `AssertToolError(tool, message)` checks its refusal, such as "Only an admin deletes an order." for a staff member.

## Share what the page shows

A message reaches the model with what its user shared from the page, and nothing else. `ShareRecord(slug, key)`, `ShareList(slug, query)`, `ShareSelection(slug, keys...)` and `ShareForm(slug, key, values)` attach one item each to the next `Send`, as the chips of the assistant's composer do. `ShareForm` takes an empty key for a create's form, and `Share` takes any `schema.SharedContext`.

::include[../../../go/examples/shop/docs/testing/assistant/tests/shared_context_test.go#testing/assistant/shared-context]{meta='title="tests/assistant_test.go"'}

The assistant reads a shared item again as the user, through `get-shared-context`, so it never shows the model what the user can't open. A shared form also offers `suggest-edits`, whose values wait beside the form's fields until the user accepts them.

## Test limits and failures

The panel holds back a user's message over the assistant's rate limit, 10 a minute unless `RateLimit` sets another, with a `429` and `Retry-After`. `RequestTo` sends a request of the assistant's routes as the user, to a path under its conversations, such as `""` for their list, to read that response.

::include[../../../go/examples/shop/docs/testing/assistant/tests/limits_test.go#testing/assistant/limits]{meta='title="tests/assistant_test.go"'}

`FailureReply` fails the step as an outage does, and the answer ends `MessageStatusFailed`. A reply's `Usage(input, output)` gives its step the tokens it spent, which count against the user's daily budget. `Held()` keeps a step open until the fake's `Release()`, so a test can `Stop` the run or `Follow` it meanwhile. `Follow` of a run that has ended answers `204`.

## Helpers

These sit beside the [testing helpers and assertions](reference.md) of the rest of the panel.

| Helper | Does |
|---|---|
| [`halogentest.FakeAssistant(t, client)`](#script-the-provider) | Replaces every panel's provider with a script |
| `Script(replies...)` | Adds one reply for each step, in order |
| `TextReply`, `CallReply`, `CallsReply`, `StepReply` | Ends an answer with words, or calls tools, with words or without |
| `FailureReply`, `Usage`, `Held` | Fails a step, spends tokens, or holds a step until `Release()` |
| `Sent()`, `AssertSent`, `AssertNotPrompted`, `halogentest.StepContains` | Read what reached the provider |
| `halogentest.NewAssistant(t, client, path, &user)` | One user's conversation, at a tenant's path such as `/admin/north-shop` in a panel with tenants |
| `Send`, `Approve`, `Decline`, `Stop`, `Follow`, `Show` | Talk, answer proposals, and read the run and the conversation |
| `ShareRecord`, `ShareList`, `ShareSelection`, `ShareForm`, `Share` | [Share what the page shows](#share-what-the-page-shows) with the next message |
| `Conversation()`, `InConversation(id)`, `RequestTo(method, path, body)`, `WithHeader` | Name the conversation, reach another one, reach any of the assistant's routes, or send a header with each request |
| `AssertStatus`, `AssertHTTPStatus`, `AssertText` | Check how the answer ended |
| `AssertToolCalled`, `AssertToolError`, `AssertProposed`, `AssertNothingProposed` | Check its calls and its proposals |
| `Text()`, `Waiting()`, `Message`, `HTTPStatus` | Read the answer as its stream built it |

## See also

- How-to: [Add the in-panel assistant](../../integrations/assistant.md)
- Explanation: [The life of a write](../../getting-started/how-it-works.md#writes)
- Testing: [Test the MCP server](mcp.md)
- Reference: [Testing helpers and assertions](reference.md)
