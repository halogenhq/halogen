# Testing Actions & Accounts

Test what your actions change, the events they send, how users log in and what each store may see.

## Introduction

An action changes your data with one click. Test what it changes, and test who may run it. This page also covers events, notifications, logins and tenants.

This test ships an order, then checks the message and the order. After that, it tries to ship the same order again:

```php title="tests/Feature/ShipOnceTest.php"
use App\Admin\Actions\MarkAsShipped;
use App\Admin\OrderResource;
use App\Enums\OrderStatus;
use App\Enums\Role;
use App\Models\Order;
use App\Models\User;
use Halogen\Schema\Status;
use Tests\TestCase;

use function Pest\Laravel\actingAs;

it('ships a pending order once', function () {
    /** @var TestCase $this */
    actingAs(User::query()->where('role', Role::Staff)->firstOrFail());
    $order = Order::query()->where('status', OrderStatus::Pending)->firstOrFail();
    $orders = $this->panel()->resource(OrderResource::class);

    $orders->callAction(MarkAsShipped::class, $order)
        ->assertNotified(Status::Success, "Order #{$order->number} shipped.");
    expect($order->refresh()->status)->toBe(OrderStatus::Shipped)
        ->and($order->shipped_at)->not->toBeNull();

    $orders->callAction(MarkAsShipped::class, $order)->assertForbidden();
});
```

The second request must answer `403`, because an order can't ship twice.

## Testing actions

### Checking the button

Compare a record that offers the action with one that doesn't:

```php title="tests/Feature/ShipButtonTest.php"
use App\Admin\Actions\MarkAsShipped;
use App\Admin\Actions\MarkSelectedAsShipped;
use App\Admin\OrderResource;
use App\Enums\OrderStatus;
use App\Enums\Role;
use App\Models\Order;
use App\Models\User;
use Halogen\Action\DeleteAction;
use Tests\TestCase;

use function Pest\Laravel\actingAs;

it('offers to ship only an open order', function () {
    /** @var TestCase $this */
    actingAs(User::query()->where('role', Role::Staff)->firstOrFail());
    $pending = Order::query()->where('status', OrderStatus::Pending)->firstOrFail();
    $delivered = Order::query()->where('status', OrderStatus::Delivered)->firstOrFail();
    $orders = $this->panel()->resource(OrderResource::class);

    $orders->search($pending->number)->index()
        ->assertRecordActionVisible(MarkAsShipped::class, $pending)
        ->assertRecordActionHidden(DeleteAction::class, $pending)
        ->assertBulkActionVisible(MarkSelectedAsShipped::class);
    $orders->search($delivered->number)->index()
        ->assertRecordActionHidden(MarkAsShipped::class, $delivered);
});
```

A button may also show but be disabled. Check this with `assertRecordActionDisabled`, which also takes the message that explains why. If the button must work, use `assertRecordActionEnabled`. If the action is a link, check its address with `assertRecordActionHasUrl`.

Buttons in other places have their own checks:

- In the header of a resource, use `assertHeaderActionVisible` or `assertHeaderActionHidden`.
- In the header of a page or a dashboard, use `assertPageActionVisible` or `assertPageActionHidden`. To check whether the button works, use `assertPageActionEnabled` or `assertPageActionDisabled`.
- Above the selected rows, use `assertBulkActionVisible` or `assertBulkActionHidden`. For a single row, use `assertBulkActionAllowed` or `assertBulkActionNotAllowed`.

Check the text of any button with `assertActionHasLabel`, and its color with `assertActionHasColor`.

### Running an action on many records

Select one record that the action accepts and one that it skips. Check both records, and the message that counts them:

```php title="tests/Feature/ShipSelectedTest.php"
use App\Admin\Actions\MarkSelectedAsShipped;
use App\Admin\OrderResource;
use App\Enums\OrderStatus;
use App\Enums\Role;
use App\Models\Order;
use App\Models\User;
use Halogen\Schema\Status;
use Tests\TestCase;

use function Pest\Laravel\actingAs;

it('ships the open orders of a selection', function () {
    /** @var TestCase $this */
    actingAs(User::query()->where('role', Role::Staff)->firstOrFail());
    $pending = Order::query()->where('status', OrderStatus::Pending)->firstOrFail();
    $delivered = Order::query()->where('status', OrderStatus::Delivered)->firstOrFail();

    $this->panel()->resource(OrderResource::class)
        ->callBulkAction(MarkSelectedAsShipped::class, [$pending, $delivered])
        ->assertNotified(Status::Warning, 'Mark as shipped: done for 1, skipped 1');

    expect($pending->refresh()->status)->toBe(OrderStatus::Shipped)
        ->and($delivered->refresh()->status)->toBe(OrderStatus::Delivered);
});
```

To run the action on every row that the list matches, use `callBulkActionOnMatching`. To leave a few rows out, name them in `except`.

### Running an action from another place

If an action runs without a record, use `callResourceAction`. For an action in the header of a page, use `callPageAction` on `$this->panel()`. It takes the class of the page first.

If your test names the class of an action that isn't on the resource or the page, it stops with a message that says where to add it.

Some actions [only run on the version that the user saw](../actions/index.md). Send this version with `version`. Without it, the test runs the action over any version.

### Testing an action with a form

Read what the form starts with. Then send a wrong value, and a right one after it:

```php title="tests/Feature/RestockTest.php"
use App\Admin\ProductResource;
use App\Enums\Role;
use App\Models\Product;
use App\Models\User;
use Tests\TestCase;

use function Pest\Laravel\actingAs;

it('adds a delivery to the stock', function () {
    /** @var TestCase $this */
    actingAs(User::query()->where('role', Role::Admin)->firstOrFail());
    $product = Product::query()->where('sku', 'KIT-2001')->firstOrFail();
    $products = $this->panel()->resource(ProductResource::class);

    $products->actionModal('restock', $product)
        ->assertOk()
        ->assertJsonMissingPath('fill.quantity');

    $products->callAction('restock', $product, ['quantity' => 0])->assertInvalid('quantity');
    $products->callAction('restock', $product, ['quantity' => 12])->assertSaved();
    expect($product->refresh()->stock)->toBe(45);
});
```

This form starts empty, so `fill` holds no quantity. You may name an action by its class, or by its name as this test does.

A form may have [a second action in its footer](../actions/modals.md). Read the form of that action with `footerActionModal`, which takes the values of the first form. Run it with `callFooterAction`.

### Testing an action inside a form

An action beside a field changes the open form and saves nothing. This one fills in the country of the chosen customer:

```php title="tests/Feature/CustomerCountryTest.php"
use App\Admin\OrderResource;
use App\Enums\Role;
use App\Models\Customer;
use App\Models\User;
use Tests\TestCase;

use function Pest\Laravel\actingAs;

it("fills the customer's country", function () {
    /** @var TestCase $this */
    actingAs(User::query()->where('role', Role::Staff)->firstOrFail());
    $customer = Customer::query()->firstOrFail();

    $this->panel()->resource(OrderResource::class)
        ->callFormAction('use-customer-country', ['customer_id' => $customer->id])
        ->assertOk()
        ->assertJsonPath('state.shipping_country', $customer->country);
});
```

To run it on the Edit form, add `record` with the record. For the form of a page, use `callPageFormAction`.

If the action [asks for input](../forms/form-actions.md#asking-for-input), pass it as `input`.

### Checking the result

Most actions end with a message. Use one of these checks:

- `assertNotified` checks the status, such as `Status::Success` or `Status::Danger`, and the title.
- `assertNotification` checks the whole message, with its text, color and buttons.
- `assertNotNotified` checks that there is no message.
- `assertSaved` checks that the action went through. It fails after a danger message or a wrong value.
- `assertActionHalted` checks that the action stopped with a danger message. In the browser, the form then stays open. Only a [browser test](index.md#testing-in-a-browser) can see that.

If the action sends the user to another page, check the address with `assertRedirect`. A download answers `409`, with the file's address in the `X-Inertia-Location` header.

### Testing Undo

If your action [can be undone](../actions/results-and-undo.md), get the address of the button with `undoUrl`. Send a `POST` to this address as the same user, and check the record.

If the user closes the message, the action can't be undone after that. Test this with a `DELETE` to the same address.

For any other button in a message, use `toastActionUrl`. Check that a button is missing with `assertNoToastAction`.

### Testing a queued action

A [queued action](../actions/queued-actions.md) runs later, in the background. The user gets a notification when it ends. Fake the bus to check which jobs wait. Without the fake, the `sync` queue of your tests runs the jobs at once, so you may check the result:

```php title="tests/Feature/ArchiveProductsTest.php"
use App\Admin\ArchiveSelected;
use App\Enums\ProductStatus;
use Illuminate\Support\Facades\Bus;
use Illuminate\Support\Facades\Notification;

it('puts the archive on the queue', function () {
    /** @var TestCase $this */
    Bus::fake();
    actingAs(User::query()->where('role', Role::Admin)->firstOrFail());

    $this->panel()->resource(ProductResource::class)
        ->callBulkAction(ArchiveSelected::class, [Product::query()->firstOrFail()]);

    $this->assertActionQueued(ProductResource::class, ArchiveSelected::class, jobs: 1);
});

it('archives the products and tells the admin', function () {
    /** @var TestCase $this */
    Notification::fake();
    $admin = User::query()->where('role', Role::Admin)->firstOrFail();
    actingAs($admin);
    $product = Product::query()->where('status', ProductStatus::Active)->firstOrFail();

    $this->panel()->resource(ProductResource::class)->callBulkAction(ArchiveSelected::class, [$product]);

    expect($product->refresh()->status)->toBe(ProductStatus::Archived);
    $this->assertDatabaseNotificationSent($admin, 'Archive: done for 1');
});
```

A bulk action has one job for every 100 records. It has a single job if it [changes all records or none](../actions/bulk-actions.md#changing-all-records-or-none), or takes the whole selection at once. The notification comes from the last step, after all the jobs.

## Testing events

Halogen sends [events](../reference/events.md) when somebody saves a record or runs an action. This test checks who made each change, and what they changed:

```php title="tests/Feature/RecordEventsTest.php"
use App\Admin\Actions\MarkAsShipped;
use App\Admin\CustomerResource;
use App\Admin\OrderResource;
use App\Enums\OrderStatus;
use App\Enums\Role;
use App\Models\Customer;
use App\Models\Order;
use App\Models\User;
use Halogen\Events\ActionRan;
use Halogen\Events\RecordUpdated;
use Illuminate\Support\Facades\Event;
use Tests\TestCase;

use function Pest\Laravel\actingAs;

it('says who moved a customer and shipped an order', function () {
    /** @var TestCase $this */
    $staff = User::query()->where('role', Role::Staff)->firstOrFail();
    actingAs($staff);
    $customer = Customer::query()->firstOrFail();
    $order = Order::query()->where('status', OrderStatus::Pending)->firstOrFail();
    Event::fake([RecordUpdated::class, ActionRan::class]);

    $this->panel()->resource(CustomerResource::class)
        ->update($customer, ['name' => $customer->name, 'email' => $customer->email, 'country' => 'Japan'])
        ->assertSaved();
    Event::assertDispatched(fn (RecordUpdated $event): bool => $event->actor === $staff->id
        && $event->record->is($customer)
        && $event->changes['country'] === 'Japan');

    $this->panel()->resource(OrderResource::class)->callAction(MarkAsShipped::class, $order)->assertSaved();
    Event::assertDispatched(fn (ActionRan $event): bool => $event->actor === $staff->id
        && $event->action === 'mark-as-shipped');
});
```

If the values of a save are wrong, Halogen must send no such event.

Logins send Laravel's own events. This test checks a wrong password:

```php title="tests/Feature/FailedLoginTest.php"
use App\Enums\Role;
use App\Models\User;
use Illuminate\Auth\Events\Failed;
use Illuminate\Support\Facades\Event;

use function Pest\Laravel\postJson;

it('leaves a trail of a wrong password', function () {
    $staff = User::query()->where('role', Role::Staff)->firstOrFail();
    Event::fake([Failed::class]);

    postJson('/admin/login', ['email' => $staff->email, 'password' => 'wrong'])->assertUnprocessable();

    Event::assertDispatched(fn (Failed $event): bool => $event->credentials['email'] === $staff->email);
});
```

Your listeners don't run while the events are faked. To test what a listener writes, leave out the fake.

To test a listener alone, create the event yourself and pass it to `handle`.

For the [activity log](../resources/activity-log.md), use `assertActivityLogged` or `assertActivityNotLogged`.

## Testing notifications

### Checking the bell

This test checks a notification that waits [behind the bell](../panels/notifications.md):

```php title="tests/Feature/SoldOutTest.php"
use App\Enums\Role;
use App\Models\Product;
use App\Models\User;
use App\Notifications\StockAlerts;
use Illuminate\Support\Facades\Notification;
use Tests\TestCase;

it('tells the admins of a product that sold out', function () {
    /** @var TestCase $this */
    Notification::fake();
    $admin = User::factory()->create(['role' => Role::Admin]);
    $staff = User::factory()->create(['role' => Role::Staff]);
    $product = Product::query()->firstOrFail();

    StockAlerts::soldOut($product);

    $this->assertDatabaseNotificationSent($admin, "{$product->name} sold out");
    $this->assertDatabaseNotificationNotSent($staff);
});
```

To check that a user received nothing, use `assertDatabaseNotificationNotSent`.

### Checking a live message

A live message goes straight to the open page. Fake the broadcasts to catch it:

```php title="tests/Feature/LiveSoldOutTest.php"
use App\Enums\Role;
use App\Models\Product;
use App\Models\User;
use App\Notifications\LiveStock;
use Halogen\Events\NotificationBroadcast;
use Illuminate\Support\Facades\Event;
use Tests\TestCase;

it('shows the admins that a product sold out', function () {
    /** @var TestCase $this */
    Event::fake([NotificationBroadcast::class]);
    $admin = User::query()->where('role', Role::Admin)->firstOrFail();
    $product = Product::query()->firstOrFail();

    LiveStock::soldOut($product);

    $this->assertNotificationBroadcast($admin, "{$product->name} sold out");
});
```

If your lists [update themselves](../panels/realtime.md), check the message about a record with `assertRecordBroadcast`, after `Event::fake([RecordsChanged::class])`.

### Testing comments and shared editing

The page about [collaboration](../panels/collaboration.md#testing) shows how to test a comment. These helpers cover the rest.

Call these methods on a resource, as in `$this->panel()->resource(OrderResource::class)`:

- Send a comment with `postMessage`, which takes the record and the text. Name colleagues in `mentions`. To answer another comment, pass its ID as `replyTo`.
- Read what others wrote with `discussion`.
- Read the shared draft of a field with `draft`.
- Send an edit of that draft with `syncDraft`, which takes the bytes of a [Yjs](https://yjs.dev) update. To start the draft, add `isInitial: true`.

- Ask the assistant with `postMessage` and `asksAssistant: true`, and [script its answer](plugins-and-apis.md#assistant). To try again where an answer failed, use `askAgain` with the answer's ID.

Each returns the response, so check it with `assertCreated`, `assertForbidden` or `assertJsonPath`. If some of the people you named can't be told, the answer lists them in `unnotified`.

For the discussion of a page, send the request to the page's address, followed by `/discussion`.

To check who hears about a comment, call `Bus::fake()` first. Then use `assertDiscussionDelivered` with the user and the `DiscussionReason`, or `assertDiscussionNotDelivered` with the user. Without the fake, the notification is already behind the bell when the request ends. To catch the `DiscussionEmail`, use `Mail::fake()`.

`Bus::fake()` also holds back the assistant's answer. Check it with `assertAssistantAsked`, which takes the record and the user, or with `assertAssistantNotAsked`.

## Testing accounts

### Testing a guest

The panel sends a guest to the login page:

```php title="tests/Feature/GuestTest.php"
use function Pest\Laravel\get;

it('sends a guest to the login page', function () {
    get('/admin/orders')->assertRedirect('/admin/login');
});
```

### Skipping the second step

If a user logs in with [a second step](../users/multi-factor-authentication.md), your test may start after this step:

```php title="tests/Feature/OrdersTest.php"
use App\Admin\OrderResource;
use App\Enums\Role;
use App\Models\User;
use Tests\TestCase;

use function Pest\Laravel\actingAs;

it('shows the orders to staff with a second factor', function () {
    /** @var TestCase $this */
    $staff = User::query()->where('role', Role::Staff)->firstOrFail();
    $staff->forceFill(['has_email_authentication' => true])->save();
    actingAs($staff);

    $this->withSecondFactorPassed($staff)->panel()->resource(OrderResource::class)->index()
        ->assertTableColumnExists('number');
});
```

### Answering the second step

To test the second step itself, log in with the password first. The test keeps the session for you. This user receives a code by email:

```php title="tests/Feature/LoginTest.php"
use App\Enums\Role;
use App\Models\User;
use Halogen\Accounts\EmailAuthenticationCode;
use Illuminate\Support\Facades\Notification;
use Tests\TestCase;

use function Pest\Laravel\actingAs;
use function Pest\Laravel\get;
use function Pest\Laravel\post;

it('logs an admin in with an emailed code', function () {
    Notification::fake();
    $olivia = User::query()->where('role', Role::Admin)->firstOrFail();
    $olivia->forceFill(['has_email_authentication' => true])->save();
    $challenge = '/admin/multi-factor-authentication/challenge';

    post('/admin/login', ['email' => $olivia->email, 'password' => 'password'])->assertRedirect($challenge);
    get($challenge)->assertOk();
    $code = Notification::sent($olivia, EmailAuthenticationCode::class)->value('code');
    post($challenge, ['provider' => 'email', 'code' => $code])->assertRedirect('/admin');

    get('/admin/orders')->assertOk();
});

it('opens the orders after the second step', function () {
    /** @var TestCase $this */
    $olivia = User::query()->where('role', Role::Admin)->firstOrFail();
    $olivia->forceFill(['has_email_authentication' => true])->save();
    actingAs($olivia);

    $this->withSecondFactorPassed($olivia)->get('/admin/orders')->assertOk();
});
```

If the code comes from an app, get it with `appAuthenticationCode`. A recovery code goes in `recovery_code` instead of `code`. A wrong code answers `422`, and the user may try again.

If you wrote a second step of your own, you may use a fake in its place. Create a `FakeMultiFactorAuthenticationProvider` with an ID such as `sms`. Then bind it in place of the real one, as in `$this->app->instance(KeyFobs::class, $fake)`:

- The fake accepts the code `123456`. To use another code, pass it as `code`.
- It asks only the users that you pass to `enable`.
- After the login, check that a code was sent with `assertPreparedFor`. After the right code, use `assertVerifiedFor`.
- If no code must be sent, such as after a wrong password, use `assertNothingPrepared`.

### Logging in with a passkey

A fake passkey takes the place of the user's device. This user adds the passkey on the profile page, then logs in with it:

```php title="tests/Feature/PasskeyTest.php"
use App\Enums\Role;
use App\Models\User;
use Halogen\Testing\FakeAuthenticator;
use Illuminate\Support\Facades\Auth;
use Tests\TestCase;

use function Pest\Laravel\actingAs;
use function Pest\Laravel\getJson;
use function Pest\Laravel\post;

it('answers the next login with a passkey of the profile', function () {
    /** @var TestCase $this */
    $staff = User::query()->where('role', Role::Staff)->firstOrFail();
    $laptop = new FakeAuthenticator;
    $factors = '/admin/multi-factor-authentication';

    actingAs($staff);
    post('/admin/confirm-password', ['password' => 'password'])->assertRedirect();
    $options = getJson("{$factors}/passkeys/create")->assertOk()->getContent();
    post("{$factors}/passkeys", ['name' => 'Work laptop', 'credential' => $laptop->create((string) $options)])->assertRedirect();
    Auth::logout();

    post('/admin/login', ['email' => $staff->email, 'password' => 'password'])->assertRedirect("{$factors}/challenge");
    $asked = $this->panel()->get('multi-factor-authentication/challenge?provider=passkey')->prop('passkeyOptions');
    post("{$factors}/challenge", ['provider' => 'passkey', 'code' => $laptop->get((string) json_encode($asked))])->assertRedirect('/admin');
});
```

The fake counts its own logins. The fake answers for the address in `app.url`. If a user adds a second passkey, give it an ID of its own with `new FakeAuthenticator($id)`.

### Confirming a password

Some pages [ask for the password again](../users/profile.md). Until the user gives it, the server refuses the action: it sends a visit to the password page with `303`, and answers `423` to a request that asks for JSON. This test gives the password. The answer is `201` for a JSON request, as the dialog over an action sends, and a redirect for a form:

```php title="tests/Feature/ConfirmPasswordTest.php"
use App\Enums\Role;
use App\Models\User;
use Halogen\Events\PasswordConfirmed;
use Illuminate\Support\Facades\Event;

use function Pest\Laravel\actingAs;
use function Pest\Laravel\post;

it('confirms the logged-in user with their password', function () {
    $staff = User::query()->where('role', Role::Staff)->firstOrFail();
    Event::fake([PasswordConfirmed::class]);
    actingAs($staff);

    post('/admin/confirm-password', ['password' => 'password'])->assertRedirect('/admin');

    Event::assertDispatched(fn (PasswordConfirmed $event): bool => $event->actor === $staff->id);
});
```

To start a test after this step, use `withPasswordConfirmed`.

### Changing an email address

If a user changes their address, the change waits until they open a link. The old address receives another link, which takes the change back. This test opens both links:

```php title="tests/Feature/RevertedAddressTest.php"
use App\Enums\Role;
use App\Models\User;
use Halogen\Accounts\EmailChangeLink;
use Halogen\Accounts\EmailChangeNotice;
use Halogen\Events\EmailChangeReverted;
use Illuminate\Support\Facades\Event;
use Illuminate\Support\Facades\Notification;

use function Pest\Laravel\actingAs;
use function Pest\Laravel\get;
use function Pest\Laravel\patch;

it('takes a change of address back from the old one', function () {
    $sam = User::query()->where('role', Role::Staff)->firstOrFail();
    $old = $sam->email;
    Notification::fake();
    Event::fake([EmailChangeReverted::class]);
    actingAs($sam);
    patch('/admin/profile', ['name' => $sam->name, 'email' => 'sam@shop.test', 'current_password' => 'password']);

    $links = [];
    foreach ([EmailChangeLink::class, EmailChangeNotice::class] as $class) {
        Notification::assertSentOnDemand($class, function (EmailChangeLink|EmailChangeNotice $mail) use (&$links): bool {
            $links[$mail::class] = $mail->url;

            return true;
        });
    }
    get($links[EmailChangeLink::class])->assertRedirect('/admin');
    expect($sam->refresh()->email)->toBe('sam@shop.test');

    get($links[EmailChangeNotice::class])->assertRedirect();
    expect($sam->refresh()->email)->toBe($old);
    Event::assertDispatched(fn (EmailChangeReverted $event): bool => $event->actor === $sam->id);
});
```

Halogen sends both links to an address instead of a user, so find them with `Notification::assertSentOnDemand`.

### Deleting an account and revoking tokens

A profile may let users [delete their account](../users/profile.md#delete-the-account).

The section is in the page's `accountDeletion` value, which you may read with `inertiaProps`. If the user may not delete the account, it has a `denial`. To delete the account, confirm the password, then send a `DELETE` request to the profile's address.

### Acting as another user

An admin may [act as another user](../users/impersonation.md). Test that the admin can stop, and that the event names both people:

```php title="tests/Feature/ImpersonationTest.php"
use App\Enums\Role;
use App\Models\User;
use Halogen\Events\ImpersonationStarted;
use Halogen\Events\ImpersonationStopped;
use Illuminate\Support\Facades\Event;

use function Pest\Laravel\actingAs;
use function Pest\Laravel\assertAuthenticatedAs;
use function Pest\Laravel\delete;
use function Pest\Laravel\get;
use function Pest\Laravel\post;

it('returns an admin from the account of a colleague', function () {
    $olivia = User::query()->where('role', Role::Admin)->firstOrFail();
    $sam = User::query()->where('role', Role::Staff)->firstOrFail();
    Event::fake([ImpersonationStarted::class, ImpersonationStopped::class]);
    actingAs($olivia);

    $link = (string) post("/admin/team/{$sam->id}/actions/impersonate")->headers->get('Location');
    get($link)->assertRedirect('/admin');
    assertAuthenticatedAs($sam);
    Event::assertDispatched(fn (ImpersonationStarted $event): bool => $event->actor === $olivia->id && $event->impersonated === $sam->id);

    delete('/admin/impersonation')->assertRedirect('/admin');
    assertAuthenticatedAs($olivia);
    Event::assertDispatched(fn (ImpersonationStopped $event): bool => $event->actor === $olivia->id && $event->impersonated === $sam->id);
});
```

The action answers with a signed link, which `impersonationUrl` returns. Open this link in your test, as the browser does. To begin a test as the other user, use `impersonatedBy` after `actingAs`. Check who acts with `assertImpersonatedBy` or `assertNotImpersonating`.

## Testing tenants

If your panel has [tenants](../users/tenancy.md), check that one store never reaches the records of another. Open the panel as the store Home, and give this helper a coupon of the store Audio:

```php title="tests/Feature/StoresTest.php"
use App\Admin\CouponResource;
use App\Models\Coupon;
use App\Models\Store;
use Tests\TestCase;

it('keeps the coupons of another store out', function () {
    /** @var TestCase $this */
    $home = Store::query()->where('slug', 'home')->firstOrFail();
    $audio = Store::query()->where('slug', 'audio')->firstOrFail();
    $coupons = $this->panel(tenant: $home)->resource(CouponResource::class);

    $coupons->assertTenantIsolation(Coupon::query()->whereBelongsTo($audio)->firstOrFail());
    $coupons->assertTenantOwns(['code' => 'SPRING15', 'percent_off' => 15, 'store_id' => $audio->id]);
});
```

The helper opens the lists and the pages of the coupon. It tries to save, delete, upload and export the coupon, to change its cells and to reorder it. It also runs each action on the coupon, and looks for it in relation managers and in the choices of selects. After that, the coupon must be as it was.

It also searches the list and the whole panel for the coupon.

Then test a save with `assertTenantOwns`. Give it two kinds of forms:

- One form that names the other store as the owner. The record must still belong to the user's store.
- As its second argument, one form for each related record of the other store that somebody might choose. The panel must refuse the form and save nothing.

To run your own query as a store, use `CurrentTenant::run`. A queued job must also run in the store that queued it, so test one.

If a store [has to pay](../users/tenant-domains-and-billing.md) first, the panel sends the browser to the billing page with `303`. A request that asks for JSON gets `402`.

## Available methods

| Option | Method | Does |
|---|---|---|
| Record action | `callAction` | Run an action on a record. |
| Bulk action | `callBulkAction`, `callBulkActionOnMatching` | Run an action on many records. |
| Other places | `callResourceAction`, `callPageAction` | Run an action without a record. |
| Form of an action | `actionModal`, `footerActionModal`, `callFooterAction` | Read an action's form, or run the one in its footer. |
| Action in a form | `callFormAction`, `callPageFormAction` | Run an action beside a field. |
| Button on a row | `assertRecordActionVisible`, `assertRecordActionHidden`, `assertRecordActionEnabled`, `assertRecordActionDisabled`, `assertRecordActionHasUrl` | Check a button on a record. |
| Button above rows | `assertBulkActionVisible`, `assertBulkActionHidden`, `assertBulkActionAllowed`, `assertBulkActionNotAllowed` | Check a bulk action. |
| Button in a header | `assertHeaderActionVisible`, `assertHeaderActionHidden`, `assertPageActionVisible`, `assertPageActionHidden`, `assertPageActionEnabled`, `assertPageActionDisabled` | Check a button in a header. |
| Look of a button | `assertActionHasLabel`, `assertActionHasColor` | Check the label or the color. |
| Message | `assertNotified`, `assertNotification`, `assertNotNotified`, `assertSaved` | Check the message after a request. |
| Stopped action | `assertActionHalted` | Check that the action stopped. |
| Undo | `undoUrl`, `toastActionUrl`, `assertNoToastAction` | Test the buttons in a message. |
| Queued action | `assertActionQueued` | Run an action's jobs in the test. |
| Events | `Event::assertDispatched` | Check an event. |
| Activity log | `assertActivityLogged`, `assertActivityNotLogged` | Check the log of a record. |
| Bell | `assertDatabaseNotificationSent`, `assertDatabaseNotificationNotSent` | Check a stored notification. |
| Live message | `assertNotificationBroadcast`, `assertRecordBroadcast` | Check a broadcast. |
| Write a comment | `mentions`, `replyTo` | Build a comment. |
| Send and read comments | `postMessage`, `discussion` | Use the discussion of a record or a page. |
| Who hears of a comment | `assertDiscussionDelivered`, `assertDiscussionNotDelivered` | Check who is told, and how. |
| Ask the assistant in a discussion | `asksAssistant`, `askAgain`, `assertAssistantAsked`, `assertAssistantNotAsked` | Ask, try again, and check what was queued. |
| Shared editing | `draft`, `syncDraft` | Test a draft that several people write. |
| Second step | `withSecondFactorPassed`, `appAuthenticationCode`, `FakeMultiFactorAuthenticationProvider` | Skip or answer the second step. |
| Fake second step | `code`, `enable`, `assertPreparedFor`, `assertVerifiedFor`, `assertNothingPrepared` | Set up the fake, and check what it was asked. |
| Passkey | `FakeAuthenticator` | Stand in for a passkey. |
| Password | `withPasswordConfirmed` | Skip or answer the password question. |
| Email links | `EmailChangeLink`, `EmailChangeNotice` | Read a link from an email. |

| Acting as a user | `impersonatedBy`, `impersonationUrl`, `assertImpersonatedBy`, `assertNotImpersonating` | Test an admin who acts as another user. |
| Tenants | `assertTenantIsolation`, `assertTenantOwns`, `CurrentTenant::run` | Keep the stores apart. |
