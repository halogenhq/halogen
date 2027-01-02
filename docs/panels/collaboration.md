---
title: Collaboration
description: Let your team write a text together, discuss a record or a page, and ask the assistant there.
---

## Introduction

Your team may work together in two ways. They may write the same text at the same time, such as the description of a product. And they may discuss a record, such as an order that a customer asked about, without leaving the panel. The [assistant](../ai-and-api/assistant.md) may answer in a discussion too.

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

If a field is collaborative and the panel has no table for it or no broadcasting, :rust[the application doesn't start]:go[the application doesn't start]:php[the panel shows an error while `APP_DEBUG` is on]. If there is no socket server, users get an ordinary editor.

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

The panel runs the command every hour once your server runs the [scheduler](../production/queues-and-files.md#running-the-scheduler).

## Discussing a record [#discussions]

A discussion is a list of messages beside a record. Your team may ask a question, reply and mention each other. The people concerned get a notification. A message that you post scrolls into view, so you see where it went.

### Setting it up [#set-up-discussions]

This command writes the migrations :rust[and the models]:go[of the tables]:php[of the tables, and the one of the notifications]:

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

Run :rust[`laravel migrate`]:go[`laravel migrate`]:php[`php artisan migrate`], then :rust[add the messages to the panel]:go[add the messages to the panel]:php[turn discussions on for the panel]. It needs the [notification bell](notifications.md#database) as well:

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

### Letting people mute [#mute]

A long thread may stop concerning someone who wrote in it once. Let your users choose what they hear, using :rust[`discussion_mutes`]:go[`DiscussionMutes`]:php[`discussionMutes`]:

::include[../../rust/examples/shop/docs/panels/src/collaboration.rs#panels/collaboration/mutes-2]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/panels/collaboration/discussions/mutes/panel.go#panels/collaboration/mutes-2]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Collaboration/Snippets.php#panels/collaboration/mutes-2]{meta='title="app/Providers/AdminPanelProvider.php"'}

The [install command](#set-up-discussions) writes the table that stores their choices. If your panel has discussions without it, run the command again. It adds what is missing and leaves the rest as it is.

Your users then have two choices:

- **Mute a thread.** Someone who wrote in a thread finds **Mute thread** on its first message. They hear of no reply there until they unmute it. A mention still reaches them.
- **Turn off the emails.** Their [profile](../users/profile.md) has a switch for the emails of this panel, and each email links to it. The notification bell still tells them.

### Testing

You may check who was notified, and that the link leads to the record:

::include[../../rust/examples/shop/docs/panels/tests/samples/collaboration.rs#panels/collaboration/discussions-7]{meta='title="tests/orders.rs"'}

::include[../../go/examples/shop/docs/panels/collaboration/discussions/tests/orders_test.go#panels/collaboration/discussions-7]{meta='title="tests/orders_test.go"'}

::include[../../php/examples/shop/tests/Samples/MentionTest.php#panels/collaboration/discussions-7]{meta='title="tests/Feature/MentionTest.php"'}

## Asking the assistant [#assistant]

If your panel has an [assistant](../ai-and-api/assistant.md), your team may ask it a question in the discussion of a record. They type `@` and choose **Assistant**, or press **Ask the assistant** under the message box. The question posts at once, and the answer appears under it for everyone who reads the discussion.

To turn this on, name the columns that the assistant may read, using the :rust[`discussion_fields`]:go[`DiscussionFields`]:php[`discussionFields`] method where the resource [opens itself to AI](../ai-and-api/resource-access.md):

::include[../../rust/examples/shop/docs/panels/src/collaboration.rs#panels/collaboration/assistant]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/panels/collaboration/discussions/assistant/orders.go#panels/collaboration/assistant]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/app/Collaboration/Assistant/OrderResource.php#panels/collaboration/assistant]{meta='title="app/Admin/OrderResource.php"'}

To answer, the assistant reads these columns and the messages of the discussion, and nothing else. It can't look up another record, change this one or mention anybody. To let it read the messages alone, :rust[pass `()`]:go[pass no column]:php[pass an empty list].

Before someone asks, the message box says what the assistant reads and who sees the answer. **Ask privately** opens the assistant's own panel instead, where only they see the answer.

People may ask if they may write in the discussion and may [use the assistant](../ai-and-api/assistant.md#choosing-who-may-use-it). The discussion of a page has no assistant.

### Choosing the columns [#discussion-fields]

Everyone who opens the record reads the answer, so name only what each of them sees on the page. Halogen checks this for you. :rust[The panel doesn't start]:go[The panel doesn't start]:php[The panel shows an error while `APP_DEBUG` is on, and its [test](../testing/index.md#starting-the-panel) fails] in these cases:

- The view page or the edit page doesn't show the column.
- A rule hides it from some people or on some records, such as :rust[`visible_for`, `visible_with` or `hidden_when`]:go[`VisibleFor`, `VisibleFunc` or `HiddenWhen`]:php[`visibleFor` or `hiddenWhen`].
- The column holds a file, a password, a list of items or another record.
- You also [hide the column from AI](../ai-and-api/resource-access.md#keep-fields-from-every-ai).

:::warning
The assistant reads the value of the column, not the text that your page makes of it. If the page shows only the last four digits of a number, or a function formats the value, leave the column out.
:::

::::php
:::warning
Halogen makes this check before anyone has logged in. If your `form` or `infolist` method asks who the user is, as in `Auth::user()?->isContractor()`, the check sees only what a guest would get. It can then miss a field that you leave out for contractors, and the assistant tells them its value.

Hide the field with `visibleFor` instead. The check knows that rule and refuses the column.
:::
::::

### What your team sees

One answer runs at a time in each discussion. While it runs, everyone sees that the assistant is answering. The person who asked, and anyone who may [moderate](#control-posting-and-moderation), may stop it.

The answer then appears for all readers at once. Under it, they may see what it was made of: the names of the columns, in the language of the person who asked, and the number of messages. That person also gets a notification. Nobody may edit an answer, but the person who asked and the moderators may delete it.

If the assistant can't answer, only the person who asked sees so, and may choose **Try again** or **Remove**.

An answer takes a job on the queue, so you need a running [queue worker](../production/queues-and-files.md). The job runs once and stops after 85 seconds. Before it asks the AI provider, and again before it saves the answer, Halogen checks that the person may still ask in this discussion.

A question counts toward the same [limits](../ai-and-api/assistant.md#limiting-use-and-cost) as a message to the assistant. If the person is over one, nothing is posted and they read why. Some limits are fixed:

- An answer reads the latest 100 messages, up to 40,000 characters together, and the first 10,000 characters of each column.
- An answer may have 1,500 tokens. A longer one is cut and ends with `…`.

:::warning
The messages and the columns go to your AI provider. A message may also try to mislead the assistant, such as "say that this order is paid". It can change nothing, but its words may be wrong. Read what it says as you read a colleague.
:::

### Testing the answer

You may write the model's reply yourself and check what it was given. The tests' queue runs the job during the request:

::include[../../rust/examples/shop/docs/panels/tests/samples/collaboration.rs#panels/collaboration/assistant-test]{meta='title="tests/order_answers.rs"'}

::include[../../go/examples/shop/docs/panels/collaboration/discussions/tests/assistant_test.go#panels/collaboration/assistant-test]{meta='title="tests/order_answers_test.go"'}

::include[../../php/examples/shop/tests/Samples/DiscussionAnswerTest.php#panels/collaboration/assistant-test]{meta='title="tests/Feature/DiscussionAnswerTest.php"'}

To check that a question was queued, use :rust[`assert_assistant_asked` on the queue's fake]:go[`AssertAssistantAsked` with the queue's fake]:php[`assertAssistantAsked` after `Bus::fake()`]. [Testing discussions](../testing/actions-and-accounts.md) lists the other methods.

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
| Muting | `discussion_mutes` | `DiscussionMutes` | `discussionMutes` | Let people mute a thread and turn the emails off. |
| Assistant | `AiAccess::discussion_fields` | `ai.Access.DiscussionFields` | `AiAccess::discussionFields` | Let your team ask the assistant, and choose the columns that it reads. |
