# Collaboration

Let your team write a text together, discuss a record or a page, and ask the assistant there.

## Introduction

Your team may work together in two ways. They may write the same text at the same time, such as the description of a product. And they may discuss a record, such as an order that a customer asked about, without leaving the panel. The [assistant](../ai-and-api/assistant.md) may answer in a discussion too.

You may use one without the other.

## Writing together

Several people may type in the same [rich editor](../forms/rich-editor.md), and each sees where the others are. You turn it on for a field using the `Collaborative` method:

```go title="admin/products.go"
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
)

// Products lets the admins write a product's description together, until
// the product is archived.
func Products() *halogen.Resource[models.Product, models.User] {
	return shopProducts().
		Form(func(p *models.Product) *form.Form {
			return form.New(
				form.NewTextInput(&p.Name).Required().MaxLength(255),
				form.NewToggleButtons(&p.Status).EnumOptions(models.ProductStatuses...),
				form.NewRichEditor(&p.Description).
					Collaborative().
					DisabledWhen(form.Field(&p.Status).Eq(models.ProductStatusArchived)).
					ColumnSpanFull(),
			)
		}).
		Table(func(p *models.Product) *table.Table {
			return table.New(table.NewTextColumn(&p.Name).Searchable())
		})
}

```

Before that, the panel needs a table for the shared text and a connection between the browsers.

### Setting it up

This command writes the migration of the table:

```bash
laravel halogen:install --collaboration
```

You name the table once, for the panel to use:

```go title="admin/collaboration_drafts.go"
import "halogenhq.dev/halogen/collaboration"

// CollaborationDrafts keeps the shared drafts of the panel's collaborative
// fields in the halogen_collaboration_drafts table, one for each field of a
// record.
var CollaborationDrafts = collaboration.New("halogen_collaboration_drafts")

```

Run `laravel migrate`, then add it to the panel using `CollaborationDrafts`. The panel also needs [broadcasting](realtime.md#set-up):

```go title="admin/panel.go"
Broadcasting().
CollaborationDrafts(CollaborationDrafts)
```

If a field is collaborative and the panel has no table for it, the application doesn't start. If there is no socket server, users get an ordinary editor.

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

The `halogen:prune` command deletes drafts that nobody has touched for 30 days. The next person starts again from the saved text. You may choose another period using `CollaborationDraftRetention`:

```go title="admin/panel.go"
Broadcasting().
CollaborationDrafts(collaborative.CollaborationDrafts).
CollaborationDraftRetention(7 * 24 * time.Hour)
```

Run the command [on a schedule](../production/queues-and-files.md), such as once a day.

## Discussing a record

A discussion is a list of messages beside a record. Your team may ask a question, reply and mention each other. The people concerned get a notification. A message that you post scrolls into view, so you see where it went.

### Setting it up

This command writes the migrations of the tables:

```bash
laravel halogen:install --discussions
```

Run `laravel migrate`, then add the messages to the panel. It needs the [notification bell](notifications.md#database) as well:

```go title="admin/panel.go"
DatabaseNotifications(Notifications).
Discussions(Discussions).
Broadcasting()
```

If you have several panels with discussions, give them all the same value.

### Turning it on for a resource

Each record has a discussion once you add `Discussions` to its resource. It appears on both the view and the edit page:

```go title="admin/orders.go"

// Orders gives each order a discussion, which the team holds while the
// order is open.
func Orders() *halogen.Resource[models.Order, models.User] {
	return shopOrders().
		Policy(halogen.Policy[models.Order, models.User]{
			ViewAny:            policies.ViewAnyOrders,
			Create:             policies.CreateOrder,
			Update:             policies.UpdateOrder,
			Delete:             policies.DeleteOrder,
			ShareViews:         policies.ShareOrderViews,
			Discuss:            policies.DiscussOrder,
			ModerateDiscussion: policies.ModerateOrderDiscussion,
		}).
		Discussions()
}

```

### Turning it on for a page

A [page of your own](custom-pages.md) may have one discussion as a whole. In a panel with tenants, each tenant has its own:

```go title="admin/shipping_desk.go"
import (
	"context"

	"go.laravel.com/auth"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/entries"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"

	"shop/models"
	"shop/policies"
)

// ShippingDesk is what the shipping desk shows of the day's work.
type ShippingDesk struct {
	ToShip int `json:"to_ship"`
}

// admins lets the shop's admins tidy up the desk's discussion.
func admins() auth.Ability[models.User] {
	return func(_ context.Context, user *models.User) error {
		return auth.Allow(user.Role == models.RoleAdmin)
	}
}

// ShippingDeskPage is the desk where the team talks the day's parcels over.
func ShippingDeskPage() *halogen.Page[ShippingDesk, models.User] {
	orders := Orders()

	return halogen.NewPage[ShippingDesk]("Shipping desk", policies.ViewPanel).
		NavigationIcon(schema.IconTruck).
		Form(func(d *ShippingDesk) *form.Form {
			return form.New(entries.NewTextEntry(&d.ToShip).Label("Orders to ship"))
		}).
		MountFunc(func(ctx context.Context, _ *models.User) (*ShippingDesk, error) {
			scoped, err := orders.ScopedQuery(ctx)
			if err != nil {
				return nil, err
			}
			toShip, err := scoped.WhereEq("status", models.OrderStatusProcessing).Count(ctx)
			if err != nil {
				return nil, err
			}
			return &ShippingDesk{ToShip: toShip}, nil
		}).
		Discussions().
		ModerateDiscussionFor(admins)
}

```

## Choosing who may write

By default, anyone who may open the record may read its discussion and write in it. People may edit and delete their own messages. You may change this in the policy of the record:

```go title="policies/orders.go"
import (
	"context"

	"go.laravel.com/auth"

	"shop/models"
)

// DiscussOrder lets the team talk an open order over; a closed order's
// thread is read-only.
func DiscussOrder(order *models.Order) auth.Ability[models.User] {
	return func(context.Context, *models.User) error {
		if order.Status.IsOpen() {
			return nil
		}
		return auth.Deny("A shipped or cancelled order's discussion is closed.")
	}
}

// ModerateOrderDiscussion lets the admins tidy up any message.
func ModerateOrderDiscussion(*models.Order) auth.Ability[models.User] {
	return func(_ context.Context, user *models.User) error {
		return auth.Allow(user.Role == models.RoleAdmin)
	}
}

```

- `Discuss` decides who may write. Here, nobody may post or reply once the order is shipped or cancelled. People may still edit and delete the messages they wrote before.
- `ModerateDiscussion` decides who may edit and delete the messages of others. By default, nobody may.

A page isn't tied to a policy, so it names its moderators itself, with `ModerateDiscussionFor` on the page.

## Mentioning a colleague

When someone types `@`, a list of colleagues appears. It offers up to eight people who may read the record. By default, it searches their name. You may search other columns too, such as the email address, using `Search` where you create the discussions:

```go title="admin/discussions.go"

// Discussions finds a colleague to mention by name or email.
var Discussions = discussions.New[models.User]("halogen_discussion_messages").
	Search("name", "email")

```

A few limits keep discussions readable:

- A message may have 10,000 characters of Markdown and mention 20 people.
- A person may post or edit 30 times a minute in the discussions of one resource, or of one page.
- Replies go one level deep, and the discussion loads 50 messages at a time.

## Notifying people

Halogen tells the people who are mentioned. When someone replies, it also tells everyone who took part in that conversation. The messages go through the queue, so you need a running [queue worker](../production/queues-and-files.md).

Before each message goes out, Halogen checks that the person may still read the record. If not, they don't receive it.

### Sending an email too

You may send an email for mentions, replies or both, using `DiscussionMail`. Halogen reads the address from your user model, which needs a `MailAddress` method:

```go title="admin/panel.go"
DatabaseNotifications(discussed.Notifications).
Discussions(discussed.Discussions).
DiscussionMail(halogen.DiscussionReasonMention)
```

There are two reasons: `halogen.DiscussionReasonMention` and `halogen.DiscussionReasonReply`.

### Letting people mute

A long thread may stop concerning someone who wrote in it once. Let your users choose what they hear, using `DiscussionMutes`:

```go title="admin/panel.go"
DatabaseNotifications(discussed.Notifications).
Discussions(discussed.Discussions).
DiscussionMail(halogen.DiscussionReasonMention, halogen.DiscussionReasonReply).
DiscussionMutes(discussed.DiscussionMutes)
```

The [install command](#set-up-discussions) writes the table that stores their choices. If your panel has discussions without it, run the command again. It adds what is missing and leaves the rest as it is.

Your users then have two choices:

- **Mute a thread.** Someone who wrote in a thread finds **Mute thread** on its first message. They hear of no reply there until they unmute it. A mention still reaches them.
- **Turn off the emails.** Their [profile](../users/profile.md) has a switch for the emails of this panel, and each email links to it. The notification bell still tells them.

### Testing

You may check who was notified, and that the link leads to the record:

```go title="tests/orders_test.go"

func TestAMentionNotifiesTheAdmin(t *testing.T) {
	client := start(t)
	admin := client.Create(factories.User)
	staff := client.Create(factories.User.State(factories.Staff))
	order, err := model.Query[models.Order]().WhereEq("status", models.OrderStatusPending).First(client.Context())
	if err != nil {
		t.Fatal(err)
	}
	notifications := notificationtest.New(client)

	halogentest.PostMessage(client.ActingAs(&staff).Client, "/admin/orders/"+order.Number,
		halogentest.NewMessageInput("Can we ship this one today?").Mention(admin)).AssertCreated()

	halogentest.AssertDiscussionNotifiedWhere(t, notifications, admin, func(n schema.Notification) bool {
		return strings.Contains(*n.Actions[0].URL, "/admin/orders/"+order.Number)
	})
}

```

## Asking the assistant

If your panel has an [assistant](../ai-and-api/assistant.md), your team may ask it a question in the discussion of a record. They type `@` and choose **Assistant**, or press **Ask the assistant** under the message box. The question posts at once, and the answer appears under it for everyone who reads the discussion.

To turn this on, name the columns that the assistant may read, using the `DiscussionFields` method where the resource [opens itself to AI](../ai-and-api/resource-access.md):

```go title="admin/orders.go"

// Orders lets the assistant answer in an order's discussion, from what
// everyone who opens the order sees.
func Orders() *halogen.Resource[models.Order, models.User] {
	return shopOrders().
		Discussions().
		AI(func(o *models.Order) *ai.Access {
			return ai.NewReadAccess().DiscussionFields(&o.Status, &o.ShippingCountry)
		})
}

```

To answer, the assistant reads these columns and the messages of the discussion, and nothing else. It can't look up another record, change this one or mention anybody. To let it read the messages alone, pass no column.

Before someone asks, the message box says what the assistant reads and who sees the answer. **Ask privately** opens the assistant's own panel instead, where only they see the answer.

People may ask if they may write in the discussion and may [use the assistant](../ai-and-api/assistant.md#choosing-who-may-use-it). The discussion of a page has no assistant.

### Choosing the columns

Everyone who opens the record reads the answer, so name only what each of them sees on the page. Halogen checks this for you. The panel doesn't start in these cases:

- The view page or the edit page doesn't show the column.
- A rule hides it from some people or on some records, such as `VisibleFor`, `VisibleFunc` or `HiddenWhen`.
- The column holds a file, a password, a list of items or another record.
- You also [hide the column from AI](../ai-and-api/resource-access.md#keep-fields-from-every-ai).

:::warning
The assistant reads the value of the column, not the text that your page makes of it. If the page shows only the last four digits of a number, or a function formats the value, leave the column out.
:::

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

```go title="tests/order_answers_test.go"

func TestTheAssistantAnswersUnderTheOrder(t *testing.T) {
	client := startWithAssistant(t)
	staff := client.Create(factories.User.State(factories.Staff))
	order, err := model.Query[models.Order]().First(client.Context())
	if err != nil {
		t.Fatal(err)
	}
	provider := halogentest.FakeAssistant(t, client).Script(halogentest.TextReply("It waits for the refund."))
	browser := provider.On(client.ActingAs(&staff).Client)

	question := halogentest.NewMessageInput("@Assistant, why is it late?").AsksAssistant()
	halogentest.PostMessage(browser, "/admin/orders/"+order.Number, question).AssertCreated()

	thread := halogentest.ReadDiscussionThread(t, halogentest.Discussion(browser, "/admin/orders/"+order.Number).AssertOK())
	if answer := thread.Messages[1].Body; answer == nil || !strings.Contains(*answer, "It waits for the refund.") {
		t.Errorf("the assistant answered %v", answer)
	}
	provider.AssertNotPrompted(order.Number)
}

```

To check that a question was queued, use `AssertAssistantAsked` with the queue's fake. [Testing discussions](../testing/actions-and-accounts.md) lists the other methods.

## Available methods

These methods turn on shared text and discussions, and decide who may take part.

| Option | Method | Does |
|---|---|---|
| Shared field | `Collaborative` | Let several people write in a rich editor. |
| Drafts | `CollaborationDrafts`, `CollaborationDraftRetention` | Store the shared text, and choose how long to keep it. |
| Discussions | `Discussions` on the panel | Store the messages. |
| Resource or page | `Discussions` | Give each record, or the page, a discussion. |
| Writing | `Discuss` | Decide who may write about a record. |
| Moderating | `ModerateDiscussion`, `ModerateDiscussionFor` | Decide who may change the messages of others. |
| Mentions | `Search` | Choose the columns that find a colleague. |
| Email | `DiscussionMail` | Send an email for mentions, replies or both. |
| Muting | `DiscussionMutes` | Let people mute a thread and turn the emails off. |
| Assistant | `ai.Access.DiscussionFields` | Let your team ask the assistant, and choose the columns that it reads. |
