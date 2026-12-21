---
title: Test the assistant
description: Script the assistant's provider, then check its tool calls, the writes it proposes, what reaches the model, and its limits.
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

`app.fake_assistant()` answers every step of the panel's assistant with the next `Reply` of its script. `Reply::call` makes a tool call, and `Reply::text` ends the answer with its words. `app.halogen().assistant(&user)` holds one conversation through the panel's routes: the first `send` opens it, and each `send` reads the answer's stream to its end.

::include[../../../rust/examples/shop/docs/testing/tests/samples/assistant.rs#testing/assistant/answer]{meta='title="tests/assistant.rs"'}

The answer's assertions read the stream as the browser does. `assert_status` checks where the answer ended, `assert_tool_called` that a call of the tool ran, and `assert_text` that the answer's words hold the text. A tool is a `Tool`, such as `Tool::ListRecords`, or its wire name, such as `"get-shared-context"`.

The fake records each step that the assistant sent. `assert_sent` passes when one step matches, and `assert_not_prompted` fails when any step holds the text, in its instructions, its messages, its tools or a tool's result. The orders' `fn ai()` keeps `notes` from every AI client, so the order's note never reaches the provider.

A step that the script has no reply for fails its answer, and the test once the fake goes out of scope. Keep the handle in a variable, `_provider` when the test reads nothing from it.

## Check a proposed write

Every write that the assistant makes waits for its user. The answer ends `AwaitingApproval` with a proposal, and nothing runs until the user answers it. `assert_proposed` names the tool and the titles of the records that the proposal shows, in order.

::include[../../../rust/examples/shop/docs/testing/tests/samples/assistant.rs#testing/assistant/approval]{meta='title="tests/assistant.rs"'}

`approve` answers every proposal that waits and reads the stream that goes on: the frozen call runs as the user, under the policies and the action's own checks, and the script's next reply closes the answer. A second approval of the same proposal answers `409`.

`decline` sends the user's reason with the refusal, or none with `None`. The call never runs, and the model reads the reason in its next step.

::include[../../../rust/examples/shop/docs/testing/tests/samples/assistant.rs#testing/assistant/decline]{meta='title="tests/assistant.rs"'}

A call that the user's policies refuse proposes nothing. `assert_tool_error(tool, words)` checks its refusal, such as "Only an admin deletes an order." for a staff member.

## Share what the page shows

A message reaches the model with what its user shared from the page, and nothing else. `share_record::<R>(key)`, `share_list::<R>(query)`, `share_selection::<R>(keys)` and `share_form::<R>(key, values)` attach one item each to the next `send`, as the chips of the assistant's composer do. `share_form` takes `None` as its key for a create's form, and `share` takes any `SharedContext`.

::include[../../../rust/examples/shop/docs/testing/tests/samples/assistant.rs#testing/assistant/shared-context]{meta='title="tests/assistant.rs"'}

The assistant reads a shared item again as the user, through `get-shared-context`, so it never shows the model what the user can't open. A shared form also offers `suggest-edits`, whose values wait beside the form's fields until the user accepts them.

## Test limits and failures

The panel holds back a user's message over the assistant's rate limit, 10 a minute unless `rate_limit` sets another, with a `429` and `Retry-After`. `request_to` sends a request of the assistant's routes as the user, to a path under its conversations, such as `""` for their list, to read that response.

::include[../../../rust/examples/shop/docs/testing/tests/samples/assistant.rs#testing/assistant/limits]{meta='title="tests/assistant.rs"'}

`Reply::failure` fails the step as an outage does, and the answer ends `Failed`. `Reply::usage(input, output)` gives a step the tokens it spent, which count against the user's daily budget. `Reply::held()` keeps a step open until the fake's `release()`, so a test can `stop` the run or `follow` it meanwhile. `follow` of a run that has ended answers `204`.

## Helpers

These sit beside the [testing helpers and assertions](reference.md) of the rest of the panel.

| Helper | Does |
|---|---|
| [`app.fake_assistant()`](#script-the-provider) | Replaces every panel's provider with a script |
| `script(replies)` | Adds one `Reply` for each step, in order |
| `Reply::text`, `call`, `calls`, `step` | Ends an answer with words, or calls tools, with words or without |
| `Reply::failure`, `usage`, `held` | Fails a step, spends tokens, or holds a step until `release()` |
| `sent()`, `assert_sent`, `assert_not_prompted` | Read what reached the provider |
| `app.halogen().assistant(&user)` | One user's conversation, under `tenant(&tenant)` first in a panel with tenants |
| `send`, `approve`, `decline`, `stop`, `follow`, `show` | Talk, answer proposals, and read the run and the conversation |
| `share_record`, `share_list`, `share_selection`, `share_form`, `share` | [Share what the page shows](#share-what-the-page-shows) with the next message |
| `conversation()`, `in_conversation(id)`, `request_to(method, path)` | Name the conversation, reach another one, or reach any of the assistant's routes |
| `assert_status`, `assert_http_status`, `assert_text` | Check how the answer ended |
| `assert_tool_called`, `assert_tool_error`, `assert_proposed`, `assert_nothing_proposed` | Check its calls and its proposals |
| `text()`, `parts()`, `chunks()`, `waiting()`, `http_status()` | Read the answer as its stream built it |

## See also

- How-to: [Add the in-panel assistant](../../integrations/assistant.md)
- Explanation: [The life of a write](../../getting-started/how-it-works.md#writes)
- Testing: [Test the MCP server](mcp.md)
- Reference: [Testing helpers and assertions](reference.md)
