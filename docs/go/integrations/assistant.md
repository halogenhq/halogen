---
title: Add the in-panel assistant
description: Turn on a Go panel's assistant, which answers your team from the panel's records, choose who opens it, approve its writes and set its limits.
type: how-to
related:
  - integrations/providers
  - integrations/screens
  - integrations/mcp-server
  - testing/assistant
prerequisites:
  - integrations
---

The assistant answers your team's questions in the side panel beside any page, from the records that each person may read. It acts as the signed-in user through the panel's own reads, writes and actions. Each write waits as a proposal until the user approves it. Each resource's [`AI` function](resource-access.md) decides what the assistant reaches, as it does for the MCP server.

## Turn the assistant on

Run `laravel halogen:install --assistant`. It writes the conversations' store in `admin/conversations.go`, the screens' store in `admin/screens.go`, and a migration for each. Add the `{Name, Run}` line that it prints for each migration to `All` in `database/migrations/migrations.go`, then run `migrate`. The migrations create four tables:

| Table | Holds |
|---|---|
| `halogen_conversations` | Each conversation's owner, panel and tenant, title and running answer |
| `halogen_conversation_messages` | Its messages: what the browser draws and what the provider needs again |
| `halogen_conversation_tokens` | The tokens that each step spent, which the [daily budget](#set-its-limits) sums |
| `halogen_screens` | The screens that users save, which [Save and share the assistant's screens](screens.md) covers |

A conversation's title and messages are encrypted with the application's key, and only their owner reads them. The title is the first message's words, cut at a word within 80 characters, until the user renames it. `assistant.NewConversations` takes the conversations' table and names the other two after it.

::include[../../../go/examples/shop/admin/conversations.go#integrations/assistant/conversation-model]{meta='title="admin/conversations.go"'}

Register the store with `Conversations`, then the assistant. `Register` returns a problem when the panel has an assistant and no conversations.

::include[../../../go/examples/shop/docs/integrations/assistant/admin/turn_on.go#integrations/assistant/turn-on]{meta='title="admin/panel.go"'}

- `Description` is the line under an empty conversation's heading.
- `Suggestions` are the questions that an empty conversation offers to start with, four at most. More are a problem that `Register` returns.
- `SuggestionsFunc` takes a function of the user in their place, such as one that offers each role the questions that it may run. The first four show.
- `Instructions` tell the model how your application works, after Halogen's own. A tool's result stays data, whatever they say.
- `KeyBindings` sets the keys that open the assistant, in place of `mod+j`.

Only the host turns the assistant on: a plugin that calls `Assistant` fails the boot.

The assistant stays off until a [provider](providers.md) serves it: `AI_PROVIDER` in the environment with its key, or one that `Provider` or `ProviderFunc` sets in code. A provider that `AI_PROVIDER` names without its key or model stops the boot, and `laravel.New` returns the reason:

```text
halogen: the admin panel's assistant: AI_PROVIDER is anthropic, and ANTHROPIC_API_KEY isn't set
```

With a provider, the top bar shows the assistant's button. `Cmd+J` or `Ctrl+J`, or **Ask the assistant** in the command palette, opens the side panel. From the sidebar's breakpoint up, it docks beside the page and stays open from page to page. Below it, it covers the page and closes as a link brings another page, and opening it again shows the same conversation.

## Choose who opens it

Every user whom the panel admits opens the assistant unless `VisibleFor` names an ability of the panel's user:

::include[../../../go/examples/shop/docs/integrations/assistant/admin/visible_for.go#integrations/assistant/visible-for]{meta='title="admin/assistant.go"'}

A user whom it refuses sees no button, and the assistant's routes answer `404`. They answer `404` while an admin acts as someone else too, so nobody reads a colleague's conversations. In a panel with tenants, a conversation belongs to its tenant, and the assistant answers under a tenant alone.

## Open what it may read and do

The assistant calls the [panel's tools](../../shared/ai-tools.md) in process, as the MCP server does, under each resource's `AI` function and the user's policies: `describe-resources`, `list-records`, `get-record`, `search-records`, `create-record`, `update-record`, `delete-record` and `run-action`. A field that `WithoutFields` keeps out never reaches the provider, even for an admin who reads it in the panel.

It has three tools of its own:

- `get-shared-context` reads what the user [shared](#share-what-the-page-shows).
- `suggest-edits` suggests values for a shared form.
- `show-screen` answers with a screen of tables, figures and charts, which [Save and share the assistant's screens](screens.md) covers.

Each call shows in the conversation as a line that says what it did, such as “Read 12 orders”, with the records that it read or wrote. The line opens to show the call's arguments by name, then as JSON, and what went to the provider.

`Action[A]()` lets the assistant propose an action that the panel's `Actions` adds or that a page's header holds, under that page's access check and the action's own. `Register` returns a problem when nothing of the panel runs `A`, or when several places do.

## Approve its writes

A create, an update, a delete or an action never runs on the model's word. The panel checks the call first, so nobody is asked about what they may not do. The run then waits with a proposal, whose records and values are frozen on the server. The conversation shows it with **Approve** and **Decline**, or **Approve all** and **Decline all** when a step proposes several writes:

- what it writes in one line, such as “Approve 40 comments”, which heads the proposal;
- up to five of the records that it writes, with a count of the rest, each by its title and the first line of the list's `CardDescription()` column, such as a comment's first line, when the user sees that column;
- each change of a create or an update, from its old value to its new one;
- the values that an action runs with, under its modal's labels and in its modal's order;
- for an action or a delete, whether it can be undone. An `Undoable()` action can, and so can a delete that the trash keeps for a user whom the policy's `Restore` lets take the records back. Any other action or delete can't.

A secret field, such as a password, shows the value that the write puts in it, and keeps the one that it replaces hidden. A bulk action's proposal leaves out each record that the action's policy refuses, that the action hides or disables, or that is gone. A call that leaves none answers the model with the policy's words.

- **Approve** runs the call as the proposal froze it, through every check again: the policies, the action's checks and the record's version of that moment. A bulk action runs on the records that the proposal names, and a delete on the record as the proposal found it. A record that changed since fails the call, which changes nothing.
- **Decline** tells the model that the user declined, and nothing runs.
- With several proposals, each one's **Approve** or **Decline** records the user's choice, and every answer goes in one request once the last proposal has one. The step goes on only when each proposal is answered.
- Once answered, a proposal leaves one line in the conversation, such as “You approved: Approve 40 comments” or “You declined: …”, which opens to its records.
- A proposal lapses after an hour. A message sent in place of an answer declines every proposal that waits.

An approved action whose run offers **Undo** shows it beside the call's line. A write's [activity log](../resources/activity-log.md) entry reads “via the assistant”, with the conversation that made it.

## Share what the page shows

The model reads only what the user shares with a message, ten things at most. The composer's chips offer the record of an Edit or View page, the list as it is filtered and sorted, a saved screen, the records selected in the list, and the form with its unsaved values. The page's record, list or screen goes with each message until the user turns its chip off. A selection or a form goes only once the user turns it on.

`get-shared-context` reads each shared item again as the user, so it never shows the model what they can't open:

- A record is read as `get-record` reads it, and a list as `list-records` does.
- A selection gives its first 20 records, and a selection of every matching record reads as its list.
- A form gives the values of the fields that its write takes from the user, without a secret, a file or a field that `WithoutFields` keeps out.
- A screen goes by its ID alone, and the model can't read its parts.

A shared form also offers `suggest-edits`. Each suggested value is checked as the form's input, then waits under its field with **Accept** and **Dismiss**, and the form's banner offers **Accept all** and **Dismiss all**. **Accept all** leaves out a field that the user edited since the suggestion came. Nothing is saved until the user saves the form, and a locked record's form offers no chip.

## Set its limits

The defaults hold each user to 10 messages a minute and 1,000,000 tokens a day, in the panel's [time zone](../panels/time-zones.md#set-the-panels-time-zone), and keep a conversation for 90 days after its last message:

::include[../../../go/examples/shop/docs/integrations/assistant/admin/limits.go#integrations/assistant/limits]{meta='title="admin/assistant.go"'}

| Limit | Default | When it's reached |
|---|---|---|
| `RateLimit` | 10 messages a minute, per user and panel | The message answers `429` with `Retry-After` |
| `DailyTokenBudget` | 1,000,000 tokens a day, per user | A message answers `429` with `Retry-After` until the next day, and a run fails before its next step |
| `MaxSteps` | 10 steps a run | The run fails, and what it wrote stays |
| Tool calls | 8 a step, 20 a run | The calls past them don't run or show, and the model reads why |
| A run's time | 5 minutes, from its start or its approval | The run fails, and what it wrote stays |
| `Retention` | 90 days after the last message | `halogen:prune` deletes the conversation |

The budget sums the tokens that the provider reports for each step in `halogen_conversation_tokens`, whatever panel or tenant spent them. A user who deletes a conversation keeps what its steps spent on that day's budget. `halogen:prune` deletes those counts after two days, since no day's budget reads them again. `WithoutDailyTokenBudget` lifts the budget, as a host that bills its provider by other means may.

## Test it

A test replaces the provider with a script, so it needs no key and no network. [Test the assistant](../testing/assistant.md) scripts the provider's replies, approves and declines proposals, shares records, and checks the limits.

## See also

- How-to: [Choose the assistant's provider](providers.md)
- How-to: [Save and share the assistant's screens](screens.md)
- Reference: [Assistant protocol](../../shared/assistant-protocol.md)
- Testing: [Test the assistant](../testing/assistant.md)
- Explanation: [One panel, three interfaces](../concepts/three-doors.md)
