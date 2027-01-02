# Collaboration

Let your team write a text together, discuss a record or a page, and ask the assistant there.

## Introduction

Your team may work together in two ways. They may write the same text at the same time, such as the description of a product. And they may discuss a record, such as an order that a customer asked about, without leaving the panel. The [assistant](../ai-and-api/assistant.md) may answer in a discussion too.

You may use one without the other.

## Writing together

Several people may type in the same [rich editor](../forms/rich-editor.md), and each sees where the others are. You turn it on for a field using the `collaborative` method:

```php title="app/Admin/ProductResource.php"
use App\Enums\ProductStatus;
use App\Models\Product;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\RichEditor;
use Halogen\Form\TextInput;
use Halogen\Form\ToggleButtons;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

use function Halogen\Form\field;

/** @extends \Halogen\Resource<Product> */
final class ProductResource extends Resource
{
    public function recordTitle(Columns $product): Column
    {
        return $product->name;
    }

    public function form(Columns $product): Form
    {
        return Form::make([
            TextInput::make($product->name)->required()->maxLength(255),
            ToggleButtons::enum($product->status)->required(),
            RichEditor::make($product->description)
                ->nullable()
                ->collaborative()
                ->disabledWhen(field($product->status)->eq(ProductStatus::Archived))
                ->columnSpanFull(),
        ]);
    }

    public function table(Columns $product): Table
    {
        return Table::make([
            TextColumn::make($product->name)->searchable(),
        ]);
    }
}
```

Before that, the panel needs a table for the shared text and a connection between the browsers.

### Setting it up

This command writes the migration of the table:

```bash
php artisan halogen:install --collaboration
```

Run `php artisan migrate`, then turn it on for the panel using `collaborationDrafts`. The panel also needs [broadcasting](realtime.md#set-up):

```php title="app/Providers/AdminPanelProvider.php"
->broadcasting()
->collaborationDrafts();
```

If a field is collaborative and the panel has no table for it, the panel shows an error while `APP_DEBUG` is on. If there is no socket server, users get an ordinary editor.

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

The `halogen:prune` command deletes drafts that nobody has touched for 30 days. The next person starts again from the saved text. You may choose another period using `collaborationDraftRetention`, in days:

```php title="app/Providers/AdminPanelProvider.php"
->broadcasting()
->collaborationDrafts()
->collaborationDraftRetention(7);
```

Run the command [on a schedule](../production/queues-and-files.md), such as once a day.

## Discussing a record

A discussion is a list of messages beside a record. Your team may ask a question, reply and mention each other. The people concerned get a notification. A message that you post scrolls into view, so you see where it went.

### Setting it up

This command writes the migrations of the tables, and the one of the notifications:

```bash
php artisan halogen:install --discussions
```

Run `php artisan migrate`, then turn discussions on for the panel. It needs the [notification bell](notifications.md#database) as well:

```php title="app/Providers/AdminPanelProvider.php"
->databaseNotifications()
->discussions()
->broadcasting();
```

If you have several panels with discussions, they share the table, and each keeps its own messages.

### Turning it on for a resource

Each record has a discussion once `hasDiscussions` of its resource returns `true`. It appears on both the view and the edit page:

```php title="app/Admin/OrderResource.php"
public function hasDiscussions(): bool
{
    return true;
}
```

### Turning it on for a page

A [page of your own](custom-pages.md) may have one discussion as a whole. In a panel with tenants, each tenant has its own:

```php title="app/Admin/Pages/ShippingDesk.php"
use Halogen\Action\Input;

final readonly class ShippingDesk implements Input
{
    public function __construct(public int $to_ship) {}
}
```

```php title="app/Admin/Pages/ShippingDeskPage.php"
use App\Enums\OrderStatus;
use App\Models\Order;
use Halogen\Attributes\Navigation;
use Halogen\Eloquent\Columns;
use Halogen\Entries\TextEntry;
use Halogen\Form\Form;
use Halogen\Page;
use Halogen\Schema\Icon;

/** @extends Page<ShippingDesk> */
#[Navigation(icon: Icon::Truck)]
final class ShippingDeskPage extends Page
{
    protected string $data = ShippingDesk::class;

    public function ability(): string
    {
        return 'open-admin';
    }

    public function mount(): ShippingDesk
    {
        return new ShippingDesk(Order::query()->where('status', OrderStatus::Processing)->count());
    }

    public function form(Columns $desk): Form
    {
        return Form::make([
            TextEntry::make($desk->to_ship)->label('Orders to ship'),
        ]);
    }

    public function hasDiscussions(): bool
    {
        return true;
    }

    public function moderateDiscussionAbility(): string
    {
        return 'moderate-shipping-desk';
    }
}
```

## Choosing who may write

By default, anyone who may open the record may read its discussion and write in it. People may edit and delete their own messages. You may change this in the policy of the record:

```php title="app/Policies/OrderPolicy.php"
use App\Models\Order;
use App\Models\User;
use Illuminate\Auth\Access\Response;

public function discuss(User $user, Order $order): Response
{
    return $order->status->isOpen()
        ? Response::allow()
        : Response::deny('A shipped or cancelled order\'s discussion is closed.');
}

public function moderateDiscussion(User $user, Order $order): bool
{
    return $user->isAdmin();
}
```

- `discuss` decides who may write. Here, nobody may post or reply once the order is shipped or cancelled. People may still edit and delete the messages they wrote before.
- `moderateDiscussion` decides who may edit and delete the messages of others. By default, nobody may.

A page isn't tied to a policy, so it names the ability of its moderators itself, with `moderateDiscussionAbility` on the page.

## Mentioning a colleague

When someone types `@`, a list of colleagues appears. It offers up to eight people who may read the record. By default, it searches their name. You may search other columns too, such as the email address, by naming all of them in `discussions`:

```php title="app/Providers/AdminPanelProvider.php"
->databaseNotifications()
->discussions('name', 'email');
```

A few limits keep discussions readable:

- A message may have 10,000 characters of Markdown and mention 20 people.
- A person may post or edit 30 times a minute in the discussions of one resource, or of one page.
- Replies go one level deep, and the discussion loads 50 messages at a time.

## Notifying people

Halogen tells the people who are mentioned. When someone replies, it also tells everyone who took part in that conversation. The messages go through the queue, so you need a running [queue worker](../production/queues-and-files.md).

Before each message goes out, Halogen checks that the person may still read the record. If not, they don't receive it.

### Sending an email too

You may send an email for mentions, replies or both, using `discussionMail`. Halogen writes to the `email` of your user model:

```php title="app/Providers/AdminPanelProvider.php"
use Halogen\Discussions\DiscussionReason;

->databaseNotifications()
->discussions()
->discussionMail(DiscussionReason::Mention);
```

There are two reasons: `DiscussionReason::Mention` and `DiscussionReason::Reply`.

### Letting people mute

A long thread may stop concerning someone who wrote in it once. Let your users choose what they hear, using `discussionMutes`:

```php title="app/Providers/AdminPanelProvider.php"
->databaseNotifications()
->discussions()
->discussionMail(DiscussionReason::Mention, DiscussionReason::Reply)
->discussionMutes();
```

The [install command](#set-up-discussions) writes the table that stores their choices. If your panel has discussions without it, run the command again. It adds what is missing and leaves the rest as it is.

Your users then have two choices:

- **Mute a thread.** Someone who wrote in a thread finds **Mute thread** on its first message. They hear of no reply there until they unmute it. A mention still reaches them.
- **Turn off the emails.** Their [profile](../users/profile.md) has a switch for the emails of this panel, and each email links to it. The notification bell still tells them.

### Testing

You may check who was notified, and that the link leads to the record:

```php title="tests/Feature/MentionTest.php"
use App\Admin\OrderResource;
use App\Enums\OrderStatus;
use App\Enums\Role;
use App\Models\Order;
use App\Models\User;
use Halogen\Discussions\DiscussionReason;
use Illuminate\Support\Facades\Bus;
use Tests\TestCase;

use function Pest\Laravel\actingAs;

it('tells an admin that a colleague mentioned them', function () {
    /** @var TestCase $this */
    Bus::fake();
    $admin = User::query()->where('role', Role::Admin)->firstOrFail();
    actingAs(User::query()->where('role', Role::Staff)->firstOrFail());
    $order = Order::query()->where('status', OrderStatus::Pending)->firstOrFail();

    $this->panel()->resource(OrderResource::class)
        ->postMessage($order, 'Can we ship this one today?', mentions: [$admin])
        ->assertCreated();

    $this->assertDiscussionDelivered($admin, DiscussionReason::Mention);
});

it('links the mention to the order', function () {
    /** @var TestCase $this */
    $admin = User::query()->where('role', Role::Admin)->firstOrFail();
    actingAs(User::query()->where('role', Role::Staff)->firstOrFail());
    $order = Order::query()->where('status', OrderStatus::Pending)->firstOrFail();

    $this->panel()->resource(OrderResource::class)->postMessage($order, 'Can we ship this one today?', mentions: [$admin]);

    expect($admin->notifications()->sole()->data)
        ->toHaveKey('actions.0.url', "/admin/orders/{$order->number}");
});
```

## Asking the assistant

If your panel has an [assistant](../ai-and-api/assistant.md), your team may ask it a question in the discussion of a record. They type `@` and choose **Assistant**, or press **Ask the assistant** under the message box. The question posts at once, and the answer appears under it for everyone who reads the discussion.

To turn this on, name the columns that the assistant may read, using the `discussionFields` method where the resource [opens itself to AI](../ai-and-api/resource-access.md):

```php title="app/Admin/OrderResource.php"
use Halogen\Ai\AiAccess;
use Halogen\Eloquent\Columns;

public function ai(Columns $order): AiAccess
{
    return AiAccess::read()->discussionFields([$order->status, $order->shipping_country]);
}
```

To answer, the assistant reads these columns and the messages of the discussion, and nothing else. It can't look up another record, change this one or mention anybody. To let it read the messages alone, pass an empty list.

Before someone asks, the message box says what the assistant reads and who sees the answer. **Ask privately** opens the assistant's own panel instead, where only they see the answer.

People may ask if they may write in the discussion and may [use the assistant](../ai-and-api/assistant.md#choosing-who-may-use-it). The discussion of a page has no assistant.

### Choosing the columns

Everyone who opens the record reads the answer, so name only what each of them sees on the page. Halogen checks this for you. The panel shows an error while `APP_DEBUG` is on, and its [test](../testing/index.md#starting-the-panel) fails in these cases:

- The view page or the edit page doesn't show the column.
- A rule hides it from some people or on some records, such as `visibleFor` or `hiddenWhen`.
- The column holds a file, a password, a list of items or another record.
- You also [hide the column from AI](../ai-and-api/resource-access.md#keep-fields-from-every-ai).

:::warning
The assistant reads the value of the column, not the text that your page makes of it. If the page shows only the last four digits of a number, or a function formats the value, leave the column out.
:::

:::warning
Halogen makes this check before anyone has logged in. If your `form` or `infolist` method asks who the user is, as in `Auth::user()?->isContractor()`, the check sees only what a guest would get. It can then miss a field that you leave out for contractors, and the assistant tells them its value.

Hide the field with `visibleFor` instead. The check knows that rule and refuses the column.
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

```php title="tests/Feature/DiscussionAnswerTest.php"
use App\Admin\OrderResource;
use App\Enums\Role;
use App\Models\Order;
use App\Models\User;
use Halogen\Testing\Reply;
use Tests\TestCase;

use function Pest\Laravel\actingAs;

it('answers under the order', function () {
    /** @var TestCase $this */
    actingAs(User::query()->where('role', Role::Staff)->firstOrFail());
    $order = Order::query()->firstOrFail();
    $provider = $this->fakeAssistant(Reply::text('It waits for the refund.'));
    $orders = $this->panel()->resource(OrderResource::class);

    $orders->postMessage($order, '@Assistant, why is it late?', asksAssistant: true)->assertCreated();

    $orders->discussion($order)->assertJsonPath('messages.1.body', 'It waits for the refund.');
    $provider->assertPrompted($order->shipping_country)->assertNotPrompted($order->number);
});
```

To check that a question was queued, use `assertAssistantAsked` after `Bus::fake()`. [Testing discussions](../testing/actions-and-accounts.md) lists the other methods.

## Available methods

These methods turn on shared text and discussions, and decide who may take part.

| Option | Method | Does |
|---|---|---|
| Shared field | `collaborative` | Let several people write in a rich editor. |
| Drafts | `collaborationDrafts`, `collaborationDraftRetention` | Store the shared text, and choose how long to keep it. |
| Discussions | `discussions` on the panel | Store the messages. |
| Resource or page | `hasDiscussions` | Give each record, or the page, a discussion. |
| Writing | `discuss` | Decide who may write about a record. |
| Moderating | `moderateDiscussion`, `moderateDiscussionAbility` | Decide who may change the messages of others. |
| Mentions | The columns in `discussions` | Choose the columns that find a colleague. |
| Email | `discussionMail` | Send an email for mentions, replies or both. |
| Muting | `discussionMutes` | Let people mute a thread and turn the emails off. |
| Assistant | `AiAccess::discussionFields` | Let your team ask the assistant, and choose the columns that it reads. |
