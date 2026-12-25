---
title: Collaboration
description: Let your team write a text together and discuss a record or a page.
type: how-to
related:
  - panels/realtime
  - panels/notifications
  - forms/rich-editor
  - resources/editing-records
---

## Introduction

Your team may work together in two ways. They may write the same text at the same time, such as the description of a product. And they may discuss a record, such as an order that a customer asked about, without leaving the panel.

You may use one without the other.

## Writing together [#collaborative-editing]

Several people may type in the same [rich editor](../forms/rich-editor.md), and each sees where the others are. You turn it on for a field using the :rust[`collaborative`]:go[`Collaborative`]:php[`collaborative`] method:

::include[../../rust/examples/shop/docs/panels/src/collaboration.rs#panels/collaboration/3]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/panels/collaboration/collaborative-editing/admin/products.go#panels/collaboration/3]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/app/Collaboration/Writing/ProductResource.php#panels/collaboration/3]{meta='title="app/Admin/ProductResource.php"'}

Before that, the panel needs a table for the shared text and a connection between the browsers.

### Setting it up

This command writes the migration :rust[and a model]:go[of the table]:php[of the table]:

:::rust
```bash
laravel halogen:install --collaboration
```

The model looks like this:
:::

:::go
```bash
laravel halogen:install --collaboration
```

You name the table once, for the panel to use:
:::

:::php
```bash
php artisan halogen:install --collaboration
```
:::

::include[../../rust/examples/shop/docs/panels/src/collaboration.rs#panels/collaboration/1]{meta='title="src/models/collaboration_draft.rs"'}

::include[../../go/examples/shop/docs/panels/collaboration/collaborative-editing/admin/collaboration_drafts.go#panels/collaboration/1]{meta='title="admin/collaboration_drafts.go"'}

Run :rust[`laravel migrate`]:go[`laravel migrate`]:php[`php artisan migrate`], then :rust[add it to the panel]:go[add it to the panel]:php[turn it on for the panel] using :rust[`collaboration_drafts`]:go[`CollaborationDrafts`]:php[`collaborationDrafts`]. The panel also needs [broadcasting](realtime.md#set-up):

::include[../../rust/examples/shop/docs/panels/src/collaboration.rs#panels/collaboration/2]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/panels/collaboration/collaborative-editing/admin/panel.go#panels/collaboration/2]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Collaboration/Snippets.php#panels/collaboration/2]{meta='title="app/Providers/AdminPanelProvider.php"'}

If a field is collaborative and the panel has no table for it, :rust[the application doesn't start]:go[the application doesn't start]:php[the panel shows an error while `APP_DEBUG` is on]. If there is no socket server, users get an ordinary editor.

### How the text is saved

What people type together is a draft. The product keeps its old description until someone presses **Save**.

- The first person to open the field starts the draft from the saved text.
- Everyone's changes go into it as they type. **Undo** only takes back your own.
- **Save** stores the draft together with the other fields, after the usual checks. Whoever saves also saves the images that colleagues added.
- If you leave without saving, the draft stays there for the others.

### Choosing who may join

A person may join if they may update the record, its form isn't locked and they may write in this field. Halogen checks this again as they type and when they add an image.

In the example above, nobody can edit the description of an archived product. If someone chooses **Archived** in their form, the text closes for them at once. Their colleagues may go on until the product is saved, because Halogen looks at the saved product.

### Deleting old drafts

The `halogen:prune` command deletes drafts that nobody has touched for 30 days. The next person starts again from the saved text. You may choose another period using :rust[`collaboration_draft_retention`]:go[`CollaborationDraftRetention`]:php[`collaborationDraftRetention`, in days]:

::include[../../rust/examples/shop/docs/panels/src/collaboration.rs#panels/collaboration/4]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/panels/collaboration/collaborative-editing/retention/panel.go#panels/collaboration/4]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Collaboration/Snippets.php#panels/collaboration/4]{meta='title="app/Providers/AdminPanelProvider.php"'}

Run the command [on a schedule](../production/queues-and-files.md), such as once a day.

## Discussing a record [#discussions]

A discussion is a list of messages beside a record. Your team may ask a question, reply and mention each other. The people concerned get a notification.

### Setting it up [#set-up-discussions]

This command writes the migration :rust[and a model]:go[of the table]:php[of the table, and the one of the notifications]:

:::rust
```bash
laravel halogen:install --discussions
```
:::

:::go
```bash
laravel halogen:install --discussions
```
:::

:::php
```bash
php artisan halogen:install --discussions
```
:::

Run :rust[`laravel migrate`]:go[`laravel migrate`]:php[`php artisan migrate`], then :rust[add the table to the panel]:go[add the table to the panel]:php[turn discussions on for the panel]. It needs the [notification bell](notifications.md#database) as well:

::include[../../rust/examples/shop/docs/panels/src/collaboration.rs#panels/collaboration/discussions-1]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/panels/collaboration/discussions/admin/panel.go#panels/collaboration/discussions-1]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Collaboration/Snippets.php#panels/collaboration/discussions-1]{meta='title="app/Providers/AdminPanelProvider.php"'}

:rust[If you have several panels with discussions, give them all the same model.]:go[If you have several panels with discussions, give them all the same value.]:php[If you have several panels with discussions, they share the table, and each keeps its own messages.]

### Turning it on for a resource

Each record has a discussion once :rust[you add `discussions` to its resource]:go[you add `Discussions` to its resource]:php[`hasDiscussions` of its resource returns `true`]. It appears on both the view and the edit page:

::include[../../rust/examples/shop/docs/panels/src/collaboration.rs#panels/collaboration/discussions-3]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/panels/collaboration/discussions/admin/orders.go#panels/collaboration/discussions-3]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/app/Collaboration/OrderResource.php#panels/collaboration/discussions-3]{meta='title="app/Admin/OrderResource.php"'}

### Turning it on for a page

A [page of your own](custom-pages.md) may have one discussion as a whole. In a panel with tenants, each tenant has its own:

::include[../../rust/examples/shop/docs/panels/src/collaboration.rs#panels/collaboration/discussions-4]{meta='title="src/admin/pages/shipping_desk.rs"'}

::include[../../go/examples/shop/docs/panels/collaboration/discussions/admin/shipping_desk.go#panels/collaboration/discussions-4]{meta='title="admin/shipping_desk.go"'}

::include[../../php/examples/shop/docs/app/Collaboration/ShippingDesk.php#panels/collaboration/discussions-4]{meta='title="app/Admin/Pages/ShippingDesk.php"'}

::include[../../php/examples/shop/docs/app/Collaboration/ShippingDeskPage.php#panels/collaboration/discussions-4]{meta='title="app/Admin/Pages/ShippingDeskPage.php"'}

## Choosing who may write [#control-posting-and-moderation]

By default, anyone who may open the record may read its discussion and write in it. People may edit and delete their own messages. You may change this in the policy of the record:

::include[../../rust/examples/shop/docs/panels/src/collaboration.rs#panels/collaboration/discussions-5]{meta='title="src/models/order.rs"'}

::include[../../go/examples/shop/docs/panels/collaboration/discussions/policies/orders.go#panels/collaboration/discussions-5]{meta='title="policies/orders.go"'}

::include[../../php/examples/shop/docs/app/Collaboration/OrderPolicy.php#panels/collaboration/discussions-5]{meta='title="app/Policies/OrderPolicy.php"'}

- :rust[`discuss`]:go[`Discuss`]:php[`discuss`] decides who may write. Here, nobody may post or reply once the order is shipped or cancelled. People may still edit and delete the messages they wrote before.
- :rust[`moderate_discussion`]:go[`ModerateDiscussion`]:php[`moderateDiscussion`] decides who may edit and delete the messages of others. By default, nobody may.

A page isn't tied to a policy, so it names :rust[its moderators itself]:go[its moderators itself]:php[the ability of its moderators itself], with :rust[`moderate_discussion`]:go[`ModerateDiscussionFor`]:php[`moderateDiscussionAbility`] on the page.

## Mentioning a colleague [#mentions]

When someone types `@`, a list of colleagues appears. It offers up to eight people who may read the record. By default, it searches their name. You may search other columns too, such as the email address, :rust[using `search` where you declare the model]:go[using `Search` where you create the discussions]:php[by naming all of them in `discussions`]:

::include[../../rust/examples/shop/src/models/discussion_message.rs#panels/collaboration/mention-search]{meta='title="src/models/discussion_message.rs"'}

::include[../../go/examples/shop/docs/panels/collaboration/discussions/search/discussions.go#panels/collaboration/mention-search]{meta='title="admin/discussions.go"'}

::include[../../php/examples/shop/docs/app/Collaboration/Snippets.php#panels/collaboration/mention-search]{meta='title="app/Providers/AdminPanelProvider.php"'}

:::rust
If your users aren't in a model called `User`, name it in the same attribute with `user`.
:::

A few limits keep discussions readable:

- A message may have 10,000 characters of Markdown and mention 20 people.
- A person may post or edit 30 times a minute in the discussions of one resource, or of one page.
- Replies go one level deep, and the discussion loads 50 messages at a time.

## Notifying people

Halogen tells the people who are mentioned. When someone replies, it also tells everyone who took part in that conversation. The messages go through the queue, so you need a running [queue worker](../production/queues-and-files.md).

Before each message goes out, Halogen checks that the person may still read the record. If not, they don't receive it.

### Sending an email too

You may send an email for mentions, replies or both, using :rust[`discussion_mail`]:go[`DiscussionMail`]:php[`discussionMail`]. :rust[Halogen reads the address from your user model, which needs a conversion to Laravel's `Address`:]:go[Halogen reads the address from your user model, which needs a `MailAddress` method:]:php[Halogen writes to the `email` of your user model:]

::include[../../rust/examples/shop/docs/panels/src/collaboration.rs#panels/collaboration/discussions-6]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/panels/collaboration/discussions/mail/panel.go#panels/collaboration/discussions-6]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Collaboration/Snippets.php#panels/collaboration/discussions-6]{meta='title="app/Providers/AdminPanelProvider.php"'}

There are two reasons: :rust[`DiscussionReason::Mention`]:go[`halogen.DiscussionReasonMention`]:php[`DiscussionReason::Mention`] and :rust[`DiscussionReason::Reply`]:go[`halogen.DiscussionReasonReply`]:php[`DiscussionReason::Reply`].

### Testing

You may check who was notified, and that the link leads to the record:

::include[../../rust/examples/shop/docs/panels/tests/samples/collaboration.rs#panels/collaboration/discussions-7]{meta='title="tests/orders.rs"'}

::include[../../go/examples/shop/docs/panels/collaboration/discussions/tests/orders_test.go#panels/collaboration/discussions-7]{meta='title="tests/orders_test.go"'}

::include[../../php/examples/shop/tests/Samples/MentionTest.php#panels/collaboration/discussions-7]{meta='title="tests/Feature/MentionTest.php"'}

## Available methods

These methods turn on shared text and discussions, and decide who may take part.

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| Shared field | `collaborative` | `Collaborative` | `collaborative` | Let several people write in a rich editor. |
| Drafts | `collaboration_drafts`, `collaboration_draft_retention` | `CollaborationDrafts`, `CollaborationDraftRetention` | `collaborationDrafts`, `collaborationDraftRetention` | Store the shared text, and choose how long to keep it. |
| Discussions | `discussions` on the panel | `Discussions` on the panel | `discussions` on the panel | Store the messages. |
| Resource or page | `discussions` in the attribute | `Discussions` | `hasDiscussions` | Give each record, or the page, a discussion. |
| Writing | `discuss` | `Discuss` | `discuss` | Decide who may write about a record. |
| Moderating | `moderate_discussion` | `ModerateDiscussion`, `ModerateDiscussionFor` | `moderateDiscussion`, `moderateDiscussionAbility` | Decide who may change the messages of others. |
| Mentions | `#[discussion(search = [..])]` | `Search` | The columns in `discussions` | Choose the columns that find a colleague. |
| Email | `discussion_mail` | `DiscussionMail` | `discussionMail` | Send an email for mentions, replies or both. |
