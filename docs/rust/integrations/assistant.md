---
title: Add the in-panel assistant
description: Turn on the assistant that answers your team from the panel's records, choose who opens it, approve its writes and set its limits.
type: how-to
related:
  - integrations/providers
  - integrations/screens
  - integrations/mcp-server
  - testing/assistant
prerequisites:
  - integrations
---

The assistant answers your team's questions beside any page of the panel, from the records they may read. It acts as the signed-in user through the panel's own reads, writes and actions, and every write waits for their approval. Each resource's [`fn ai`](resource-access.md) decides what it reaches, as it does for the MCP server.

## Turn the assistant on

`laravel halogen:install --assistant` writes the model that keeps the conversations, the screens' model beside it, and one migration of four tables: `halogen_conversations`, `halogen_conversation_messages`, `halogen_conversation_tokens`, which counts each user's tokens for the [budget](#set-its-limits), and `halogen_screens`. The conversation's title and messages are encrypted at rest, and only their owner reads them.

::include[../../../rust/examples/shop/src/models/conversation.rs#integrations/assistant/conversation-model]{meta='title="src/models/conversation.rs"'}

Register the store with `conversations::<Conversation>()`, then the assistant. The panel fails to boot when it has an assistant and no conversations.

::include[../../../rust/examples/shop/docs/integrations/src/assistant.rs#integrations/assistant/turn-on]{meta='title="src/admin/mod.rs"'}

- `description` is the line under an empty conversation's heading.
- `suggestions` are the questions that it offers to start with, four at most. `suggestions_with` takes a closure over the user in their place, such as one that offers each role the questions that it may run, of which the first four show.
- `instructions` tell the model how your application works, after Halogen's own. A tool's result stays data, whatever they say.

The assistant is off until `.env` names a provider in `AI_PROVIDER`, with its key. [Choose the assistant's provider](providers.md) lists them, and `halogen:doctor` reports a provider that it names without its key or model. With a provider, the top bar shows the assistant's button, and `Mod+J` or **Ask the assistant** in the command palette opens it beside the page.

## Choose who opens it

Every user whom the panel admits opens the assistant unless `visible_for` names a policy method without a record:

::include[../../../rust/examples/shop/docs/integrations/src/assistant.rs#integrations/assistant/visible-for]{meta='title="src/admin/mod.rs"'}

A user whom it refuses sees no button, and the assistant's routes answer `404`. An admin who acts as someone else has no assistant, so nobody reads a colleague's conversations. In a panel with tenants, a conversation belongs to its tenant. Only the host turns the assistant on: a plugin that does fails the boot.

## Open what it may read and do

The assistant calls the [MCP server's tools](../../shared/ai-tools.md) in process, under each resource's `fn ai` and the user's policies: `describe-resources`, `list-records`, `search-records`, `get-record`, `create-record`, `update-record`, `delete-record` and `run-action`. A field that `without_fields` leaves out never reaches the provider, even for an admin who reads it in the panel.

It has three tools of its own. `get-shared-context` reads what the user shared, `suggest-edits` suggests values for a shared form, and `show-screen` answers with a screen of tables, figures and charts, which [Save and share the assistant's screens](screens.md) covers.

`action::<A>()` lets the assistant propose an action that the panel or a page's header adds, under that page's access check and the action's own.

## Approve its writes

A create, an update, a delete or an action never runs when the model asks. The answer waits for the user with a card headed by what it writes, such as “Approve 10 comments”, that names up to five of its records with the count of the rest, each change from its old value to its new one, the values that an action runs with under its modal's labels, and whether the write can be undone, with **Approve** and **Decline**, or **Approve all** and **Decline all** for several, whose own answers go together once each has one. Each record shows its title and, under it, the first line of the list's `card_description()` column, such as a comment's first line, when the user sees that column. An undoable action can be undone, and so can a delete that the trash keeps for a user whom the policy's `restore` lets take the records back; any other action and delete can't, and a create or an update says neither. A secret field, such as a password, shows the value that the model wrote, and keeps the one before hidden. The checks run first, so nobody is asked about what they refuse: a bulk action's card leaves out each record that the action's policy refuses, that the action hides or disables, or that is gone, and a call that leaves none answers the model with the policy's words.

- **Approve** runs the call as the card shows it, under the policies, the record's version and the action's checks of that moment: a bulk action on the records that the card names, and a delete on the record as the card found it. A record that changed since fails the call, which changes nothing.
- **Decline** sends the user's reason to the model, and nothing runs.
- Once answered, the card leaves one line in the conversation, such as “You approved: Approve 10 comments”, which opens to its records.
- A card lapses after an hour, and a message sent in place of an answer declines it.

A write's [activity log](../resources/activity-log.md) entry reads “via the assistant”, with the conversation that made it.

## Share what the page shows

The model reads only what the user shares. The composer's chips offer the record on the page, the list as it is filtered, the records selected in it, or the form with its unsaved values, and each starts off. The assistant reads a shared item again as the user, so it never shows the model what they can't open, and a selection shares 20 records at most.

A shared form also offers `suggest-edits`. Its values wait beside the form's fields, each checked as the form's input, until the user accepts or dismisses them. Nothing is saved until the user saves the form.

## Set its limits

The defaults hold each user to 10 messages a minute and 1,000,000 tokens a day, in the panel's [time zone](../panels/time-zones.md#set-the-panels-time-zone), and keep a conversation for 90 days after its last message:

::include[../../../rust/examples/shop/docs/integrations/src/assistant.rs#integrations/assistant/limits]{meta='title="src/admin/mod.rs"'}

| Limit | Default | When it's reached |
|---|---|---|
| `rate_limit` | 10 messages a minute, per user | The message answers `429` with `Retry-After` |
| `daily_token_budget` | 1,000,000 tokens a day, per user | The message answers `429` until the next day, and a run ends before its next step |
| `max_steps` | 10 calls of the model per answer, at most 50 | The answer ends with what it wrote |
| Calls of the tools | 8 a step, 20 an answer | The calls past them don't run and don't show, and the model reads why |
| An answer's time | 5 minutes, from its start or its approval | The answer ends with what it wrote |
| `retention` | 90 days after the last message | `halogen:prune` deletes the conversation |

The budget counts each step's tokens in `halogen_conversation_tokens`, so deleting a conversation leaves its tokens counted for the day. `halogen:prune` deletes the counts older than two days with the conversations past their retention. `without_daily_token_budget` lifts the budget, as a host that bills its provider by other means may.

## Test it

A test replaces the provider with a script, so it needs no key and no network. [Test the assistant](../testing/assistant.md) scripts the provider's replies, approves and declines proposals, shares records, and checks the limits.

## See also

- How-to: [Choose the assistant's provider](providers.md)
- How-to: [Save and share the assistant's screens](screens.md)
- Testing: [Test the assistant](../testing/assistant.md)
- Explanation: [One panel, three interfaces](../concepts/three-doors.md)
