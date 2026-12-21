---
title: Collaborative editing and discussions
description: Share rich text drafts and discuss a record or page with colleagues who can open it.
type: how-to
related:
  - panels/realtime
  - panels/notifications
  - forms/rich-editor
  - resources/lifecycle-hooks
  - testing/events-and-notifications
---

Use a shared draft for the description that customers will read. Use a discussion for the team's questions about it.

## Collaborative editing

Run `laravel halogen:install --collaboration` and migrate the draft table. Enable [broadcasting](realtime.md#set-up) so editors can see each other's changes and carets.

::include[../../rust/examples/shop/docs/panels/src/collaboration.rs#panels/collaboration/1]{meta='title="src/models/collaboration_draft.rs"'}

::include[../../go/examples/shop/docs/panels/collaboration/collaborative-editing/admin/collaboration_drafts.go#panels/collaboration/1]{meta='title="admin/collaboration_drafts.go"'}

::include[../../rust/examples/shop/docs/panels/src/collaboration.rs#panels/collaboration/2]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/panels/collaboration/collaborative-editing/admin/panel.go#panels/collaboration/2]{meta='title="admin/panel.go"'}

| Option | Rust | Go | Does |
|---|---|---|---|
| Draft store | `collaboration_drafts` | `CollaborationDrafts` | Keeps a separate document for each panel, resource, record and field. |
| Shared field | `collaborative` | `Collaborative` | Lets editors work together on a rich text field. |
| Idle lifetime | `collaboration_draft_retention` | `CollaborationDraftRetention` | Sets how long to retain an inactive draft. |

Boot rejects a collaborative field without a store. Without a socket connection configured, users get the regular [rich editor](../rust/forms/rich-editor.md).

### Limit who can join

Shop shares product descriptions until a product is archived.

::include[../../rust/examples/shop/docs/panels/src/collaboration.rs#panels/collaboration/3]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/panels/collaboration/collaborative-editing/admin/products.go#panels/collaboration/3]{meta='title="admin/products.go"'}

An editor needs update access to the scoped record, an unlocked form and permission to write the field. The server checks the saved product when an editor joins, syncs or attaches an image. Selecting **Archived** locally doesn't close the shared document until someone saves the product.

### Save the description

The first editor starts a missing draft from the stored description. As people type, the server merges their changes into the draft and relays them to the other editors. **Undo** and **Redo** apply to the current editor's own changes.

Anyone editing the document can save an image that a colleague attached. On save, stored paths replace the draft's upload tokens.

**Save** submits the shared value with the other fields. Authorization, validation and the [record version check](../resources/lifecycle-hooks.md) still apply. Closing the editor without saving leaves the shared draft available to colleagues.

### Prune idle drafts

Run `halogen:prune` to remove drafts idle for 30 days by default. Set a positive retention period to change the cutoff. After pruning, the next editor starts from the last saved description.

::include[../../rust/examples/shop/docs/panels/src/collaboration.rs#panels/collaboration/4]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/panels/collaboration/collaborative-editing/retention/panel.go#panels/collaboration/4]{meta='title="admin/panel.go"'}

## Discussions

Run `laravel halogen:install --discussions`, migrate the table and register the store alongside [database notifications](notifications.md#database). Use the same store on every panel with discussions.

::include[../../rust/examples/shop/docs/panels/src/collaboration.rs#panels/collaboration/discussions-1]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/panels/collaboration/discussions/admin/panel.go#panels/collaboration/discussions-1]{meta='title="admin/panel.go"'}

### Choose where the thread belongs

Enable :rust[`discussions`]:go[`Discussions`] on the resource for one discussion per record, shared by View and Edit.

::include[../../rust/examples/shop/docs/panels/src/collaboration.rs#panels/collaboration/discussions-3]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/panels/collaboration/discussions/admin/orders.go#panels/collaboration/discussions-3]{meta='title="admin/orders.go"'}

Enable it on a schema page for questions about the whole page. Each tenant gets its own page thread.

::include[../../rust/examples/shop/docs/panels/src/collaboration.rs#panels/collaboration/discussions-4]{meta='title="src/admin/pages/shipping_desk.rs"'}

::include[../../go/examples/shop/docs/panels/collaboration/discussions/admin/shipping_desk.go#panels/collaboration/discussions-4]{meta='title="admin/shipping_desk.go"'}

### Control posting and moderation

Readers need access to the page or to View or Edit for the scoped record. Record readers can post and reply unless the policy restricts them. Authors can edit and delete their own messages.

| Option | Rust | Go | Does |
|---|---|---|---|
| Post | `discuss` | `Discuss` | Restricts writing on a record. |
| Moderate records | `moderate_discussion` | `ModerateDiscussion` | Allows changes to other authors' messages. |
| Moderate pages | `moderate_discussion` | `ModerateDiscussionFor` | Selects moderators for a schema page. |
| Email | `discussion_mail` | `DiscussionMail` | Adds mail for mentions, replies or both. |

Shop closes posting once an order leaves the open states.

::include[../../rust/examples/shop/docs/panels/src/collaboration.rs#panels/collaboration/discussions-5]{meta='title="src/models/order.rs"'}

::include[../../go/examples/shop/docs/panels/collaboration/discussions/policies/orders.go#panels/collaboration/discussions-5]{meta='title="policies/orders.go"'}

### Mention a colleague

The sheet loads 50 messages at a time. Write up to 10,000 characters of Markdown. Replies go one level deep. Posting and editing share a limit of 30 requests per minute per user.

The mention picker searches names and offers up to eight readers. Mention up to 20 people. A reply also notifies participants in its thread.

:::rust
Set `user` on `#[discussion]` for another user model and `search` for other columns, such as `[User::name, User::email]`.
:::

:::go
Set `Search("name", "email")` on the discussion store to search both columns.
:::

### Deliver notifications

Run the queue worker. Delivery checks access again in the original panel and tenant. A colleague who loses access while a job waits gets no message. To email mentions too, select that reason on the panel.

::include[../../rust/examples/shop/docs/panels/src/collaboration.rs#panels/collaboration/discussions-6]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/panels/collaboration/discussions/mail/panel.go#panels/collaboration/discussions-6]{meta='title="admin/panel.go"'}

Check the recipient and the discussion link with the notification assertions.

::include[../../rust/examples/shop/docs/panels/tests/samples/collaboration.rs#panels/collaboration/discussions-7]{meta='title="tests/orders.rs"'}

::include[../../go/examples/shop/docs/panels/collaboration/discussions/tests/orders_test.go#panels/collaboration/discussions-7]{meta='title="tests/orders_test.go"'}
